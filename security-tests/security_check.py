"""Attacks a local copy of the API: injection, password overload, access rules, tokens, 2FA and invites.

Usage: python3 security-tests/security_check.py [--only TEXT]
"""

import argparse
import json
import re
import statistics
import subprocess
import sys
import time
import uuid

import harness
from harness import (DB_PASSWORD, GENERAL_ID, JWT_SECRET, OTP_SECRET, PASSWORD, Server, Session, Suite, Unavailable,
                     add_users, ensure_database, expect, in_parallel, jwt_part, make_jwt, new_user, percentile,
                     refresh_cookie, scalar, sign_in, sql, start_login, task_sql, use_for_sign_in, user_sql)

suite = Suite("Security check")
MOVE = "POST /tasks/{id}/move"
MARKUP = "<script>alert('x')</script><img src=x onerror=\"alert(1)\">&amp;{{7*7}}"
SQL_STRINGS = ["' OR '1'='1", "' OR 1=1 --", "'; DROP TABLE tasks; --", "'; SELECT pg_sleep(4); --",
               "' UNION SELECT hashed_password FROM users --", "\\'; DELETE FROM users; --", "$1", "1); DROP TABLE users; --",
               "' || (SELECT version()) || '"]
LOGIN_ROUTE, VERIFY = "/auth/login", "/auth/verify-2fa"
REFRESH, LOGOUT = "/auth/refresh", "/auth/logout"
HAS_REFRESH = ["POST /auth/refresh", "POST /auth/logout"]

main_server = production = None
api = admin = alice = bob = world = None
seen_secrets = set()


class World:
    """IDs of a small set of teams, boards and tasks stored directly in the database."""

    def __init__(self):
        """Stores two teams. Alice is in the first, Bob in both, and most tasks are Bob's."""
        self.team, self.board, self.far_team, self.far_board = (str(uuid.uuid4()) for _ in range(4))
        statements = [f"INSERT INTO teams (id, name) VALUES ('{self.team}','Near {self.team[:6]}'), ('{self.far_team}','Far {self.far_team[:6]}');"
                      f"INSERT INTO boards (id, team_id, name) VALUES ('{self.board}','{self.team}','Near'), ('{self.far_board}','{self.far_team}','Far');"
                      f"INSERT INTO team_members (team_id, user_id) VALUES ('{self.team}','{alice['id']}'),('{self.team}','{bob['id']}'),('{self.far_team}','{bob['id']}');"]

        def task(name, assignee, **columns):
            """Adds one task and keeps its ID under the given name."""
            identity, statement = task_sql(admin["id"], assignee and assignee["id"], f"{name} {uuid.uuid4().hex[:8]}",
                                           **{"board_id": self.board, **columns})
            setattr(self, name, identity)
            statements.append(statement)
        task("own", alice)
        task("other", bob, description="bob-only-secret")
        task("free", None)
        task("far", bob, board_id=self.far_board)
        task("hidden_parent", bob)
        task("own_child", alice, parent_id=self.hidden_parent)
        task("own_parent", alice)
        task("hidden_child", bob, parent_id=self.own_parent, status="done", completed_at="now")
        self.link = str(uuid.uuid4())
        statements.append(f"INSERT INTO task_links (id, source_id, target_id, kind) VALUES ('{self.link}','{self.own}','{self.other}','blocks');"
                          f"INSERT INTO notifications (user_id, task_id, message) VALUES ('{bob['id']}','{self.other}','bob-note');")
        sql("".join(statements))


def case(group, name, needs=(), alone=False):
    """Shorthand for adding a case to a group."""
    return suite.case(name, needs=needs, alone=alone, group=group)


def cases(group, name, options, needs=(), alone=False):
    """Decorator adding one case per option. The option is passed to the function."""
    def register(function):
        """Adds every case."""
        for label, *values in options:
            suite.case(f"{name}: {label}", needs=values.pop() if callable(needs) else needs, alone=alone, group=group)(
                lambda values=values: function(*values))
        return function
    return register


def same_answer(first, second, what):
    """Asserts that two replies cannot be told apart."""
    assert (first.status, first.json) == (second.status, second.json), f"{what} differ: {first} and {second}"


def invite(**changes):
    """Creates an invite through the API and returns the response body."""
    body = {"email": f"i{uuid.uuid4().hex[:12]}@test.local", "full_name": "New Person", "role": "staff",
            "team_ids": [GENERAL_ID], **changes}
    answer = expect(api.post("/invites", body, admin["token"]), 201).json
    seen_secrets.add(answer["token"])
    return answer


# ---- Injection

INJECTION_POINTS = [
    ("login email", (400, 401), lambda text: api.post(LOGIN_ROUTE, {"email": text + "@x.y", "password": "x"}), []),
    ("login password", (401,), lambda text: api.post(LOGIN_ROUTE, {"email": f"{uuid.uuid4().hex}@x.y", "password": text}), []),
    ("2FA code", (400,), lambda text: api.post(VERIFY, {"login_challenge_id": str(uuid.uuid4()), "code": text}), []),
    ("2FA challenge ID", (400,), lambda text: api.post(VERIFY, {"login_challenge_id": text, "code": "123456"}), []),
    ("bearer token", (401,), lambda text: api.get("/auth/me", text), []),
    ("email log query", (400, 404), lambda text: api.get("/dev/email-logs/latest?email=" + quote(text + "@x.y")), []),
    ("task title", (201,), lambda text: api.post("/tasks", {"title": text}, admin["token"]), []),
    ("task description", (201,), lambda text: api.post("/tasks", {"title": "t", "description": text}, admin["token"]), []),
    ("task status", (400,), lambda text: api.post("/tasks", {"title": "t", "status": text}, admin["token"]), []),
    ("edited title", (200,), lambda text: api.patch(f"/tasks/{world.free}", {"title": text}, admin["token"]), []),
    ("task ID in the path", (400,), lambda text: api.patch("/tasks/" + quote(text), {"title": "t"}, admin["token"]), []),
    ("assignee email", (400, 404), lambda text: api.post("/tasks/assign", {"task_ids": [world.free], "assignee_email": text + "@x.y"}, admin["token"]), []),
    ("assigned task IDs", (400,), lambda text: api.post("/tasks/assign", {"task_ids": [text], "assignee_email": "a@b.c"}, admin["token"]), []),
    ("list limit", (400,), lambda text: api.get("/tasks?limit=" + quote(text), admin["token"]), []),
    ("list offset", (400,), lambda text: api.get("/tasks?offset=" + quote(text), admin["token"]), []),
    ("team name", (201,), lambda text: api.post("/teams", {"name": text + uuid.uuid4().hex[:8]}, admin["token"]), ["POST /teams"]),
    ("board name", (201,), lambda text: api.post("/boards", {"team_id": world.team, "name": text + uuid.uuid4().hex[:8]}, admin["token"]), ["POST /boards"]),
    ("board list filter", (400,), lambda text: api.get("/boards?team_id=" + quote(text), admin["token"]), ["GET /boards"]),
    ("board tasks assignee filter", (200, 400, 404), lambda text: api.get(f"/boards/{world.board}/tasks?assignee_email=" + quote(text), admin["token"]), ["GET /boards/{id}/tasks"]),
    ("board tasks priority filter", (400,), lambda text: api.get(f"/boards/{world.board}/tasks?priority=" + quote(text), admin["token"]), ["GET /boards/{id}/tasks"]),
    ("report team filter", (400,), lambda text: api.get("/reports/progress?team_id=" + quote(text), admin["token"]), ["GET /reports/progress"]),
    ("report board filter", (400,), lambda text: api.get("/reports/progress?board_id=" + quote(text), admin["token"]), ["GET /reports/progress"]),
    ("link kind", (400,), lambda text: api.post(f"/tasks/{world.free}/links", {"target_id": world.other, "kind": text}, admin["token"]), ["POST /tasks/{id}/links"]),
    ("move neighbour", (400,), lambda text: api.post(f"/tasks/{world.free}/move", {"status": "todo", "after_id": text}, admin["token"]), [MOVE]),
    ("invite name", (201,), lambda text: api.post("/invites", {"email": f"{uuid.uuid4().hex}@x.y", "full_name": text, "role": "staff", "team_ids": []}, admin["token"]), ["POST /invites"]),
    ("invite email", (201, 400), lambda text: api.post("/invites", {"email": text + uuid.uuid4().hex + "@x.y", "full_name": "n", "role": "staff", "team_ids": []}, admin["token"]), ["POST /invites"]),
    ("invite preview token", (400, 401, 404, 410), lambda text: api.post("/invites/preview", {"token": text}), ["POST /invites/preview"]),
    ("invite accept token", (400, 401, 404, 410), lambda text: api.post("/invites/accept", {"token": text, "password": PASSWORD}), ["POST /invites/accept"]),
]


def quote(text):
    """Percent-encodes text for a URL."""
    from urllib.parse import quote as encode
    return encode(text, safe="")


@cases("Injection", "SQL strings do nothing", INJECTION_POINTS, needs=callable)
def sql_injection(allowed, send):
    """Sends every SQL string to one input and checks status, speed, stored text and leaks."""
    for text in SQL_STRINGS:
        reply = expect(send(text), allowed)
        assert reply.ms < 3000, f"{text!r} took {reply.ms:.0f} ms, so pg_sleep may have run"
        assert b"argon2" not in reply.raw and b"PostgreSQL" not in reply.raw and b"syntax" not in reply.raw, reply
        if reply.status in (200, 201) and isinstance(reply.json, dict):
            stored = [value for key, value in reply.json.items() if key in ("title", "description", "name", "full_name")]
            assert not stored or any(value.startswith(text) for value in stored), f"stored text changed: {stored}"


@case("Injection", "SQL strings in the login never sign anyone in")
def sql_login_bypass():
    """Combines real emails with SQL strings in both fields."""
    for user, text in zip(add_users(len(SQL_STRINGS)), SQL_STRINGS):
        expect(api.login(user["email"], text), 401, "invalid_credentials")
        expect(api.login(user["email"] + text), (400, 401))


@case("Injection", "Script tags come back unchanged as JSON")
def stored_markup():
    """Stores markup in a title and reads it from every place that shows it."""
    user = add_users(1)[0]
    created = expect(api.post("/tasks", {"title": MARKUP, "description": MARKUP}, admin["token"]), 201)
    assert created.json["title"] == created.json["description"] == MARKUP
    expect(api.post("/tasks/assign", {"task_ids": [created.json["id"]], "assignee_email": user["email"]}, admin["token"]), 200)
    for path in ("/tasks/view-my-tasks", "/notifications"):
        reply = expect(api.get(path, user["token"]), 200)
        assert reply.headers["Content-Type"].split(";")[0] == "application/json", reply.headers["Content-Type"]
        assert MARKUP in json.dumps(reply.json, ensure_ascii=False).replace('\\"', '"'), "text was changed"


@case("Injection", "Script tags in team and board names come back unchanged", ["POST /teams", "POST /boards"])
def stored_markup_names():
    """Stores markup in both names."""
    name = MARKUP[:60] + uuid.uuid4().hex[:8]
    team = expect(api.post("/teams", {"name": name}, admin["token"]), 201)
    board = expect(api.post("/boards", {"team_id": team.json["id"], "name": name}, admin["token"]), 201)
    assert team.json["name"] == board.json["name"] == board.json["team_name"] == name


@case("Injection", "Line breaks in emails are refused and add no header or log line")
def email_line_breaks():
    """Puts line breaks and a fake log entry into the email."""
    marker = "FAKE-" + uuid.uuid4().hex
    for gap in ("\r\n", "\n", "\r", "\u2028", "\u0085"):
        reply = expect(api.login(f"a{gap}Set-Cookie:{marker}=1{gap}b@test.local"), 400, "validation_error")
        assert "Set-Cookie" not in reply.headers and marker not in str(reply.headers)
    for path in (f"/tasks/%0d%0a{marker}", f"/x?email=%0a{marker}"):
        api.get(path, admin["token"], headers={"User-Agent": "test"})
    time.sleep(0.2)
    assert not [line for line in main_server.log().splitlines() if line.startswith(marker)], "a fake log line was written"


@case("Injection", "Terminal control characters in emails are refused", ["POST /invites"])
def email_control_characters():
    """Invites an address with escape codes, which would reach the console with the login code."""
    for mark in ("\x1b[2J", "\x07", "\x08", "\u202e"):
        reply = api.post("/invites", {"email": f"a{mark}{uuid.uuid4().hex}@test.local", "full_name": "n", "role": "staff",
                                      "team_ids": []}, admin["token"])
        expect(reply, 400, "validation_error")


@case("Injection", "NUL, broken Unicode, wrong types and deep JSON give 400")
def odd_input():
    """Sends input that often causes a 500."""
    expect(api.post("/tasks", {"title": "a\0b"}, admin["token"]), 400, "validation_error")
    expect(api.login("a\0@b.c"), 400, "validation_error")
    for raw in (b'{"title":"\\ud800"}', b'{"title":"\xff"}', b'{"title":' + b"[" * 30000, b'{"title":{"$ne":null}}',
                b'{"title":["a"]}', b'{"title":1e999}', b'{"title":"a","title":"b"}'):
        expect(api.call("POST", "/tasks", raw=raw, token=admin["token"]), 400, "validation_error")


# ---- Password overload

@case("Password overload", "Password length limit: 128 characters pass, 129 do not")
def password_length():
    """Checks both sides of the limit."""
    email = f"{uuid.uuid4().hex}@test.local"
    expect(api.login(email, "x" * 128), 401, "invalid_credentials")
    expect(api.login(email, "x" * 129), 400, "validation_error")


@case("Password overload", "The limit counts characters, as the contract says, not bytes")
def password_characters():
    """Uses 128 two-byte characters."""
    expect(api.login(f"{uuid.uuid4().hex}@test.local", "é" * 128), 401, "invalid_credentials")


@case("Password overload", "Long passwords are refused without hashing", alone=True)
def long_password_cheap():
    """Compares the time of a normal wrong login with refused long ones."""
    normal = statistics.median(api.login(f"{uuid.uuid4().hex}@test.local", "wrong").ms for _ in range(15))
    refused = statistics.median(expect(api.login("a@b.c", "x" * 60_000), 400).ms for _ in range(15))
    suite.note(f"A login with hashing takes about {normal:.0f} ms. A refused long password takes {refused:.1f} ms.")
    assert refused < normal / 2, f"refused in {refused:.1f} ms, hashing takes {normal:.1f} ms"


@case("Password overload", "Huge bodies give 413 and are not read to the end", alone=True)
def huge_bodies():
    """Announces 5 GB and sends 80 KB of it, with and without a stated length."""
    head = f"POST {LOGIN_ROUTE} HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\n"
    started = time.perf_counter()
    answer = api.socket_send((head + "Content-Length: 5000000000\r\n\r\n").encode() + b" " * 80_000, wait=3)
    assert b" 413 " in answer, f"announced 5 GB: {answer[:100]!r}"
    chunk = b"4000\r\n" + b" " * 0x4000 + b"\r\n"
    answer = api.socket_send((head + "Transfer-Encoding: chunked\r\n\r\n").encode() + chunk * 5, wait=3)
    assert b" 413 " in answer, f"chunked: {answer[:100]!r}"
    assert time.perf_counter() - started < 8


@case("Password overload", "200 logins at once leave other requests responsive", alone=True)
def login_flood():
    """Floods the login with different unknown emails and times normal reads meanwhile."""
    reads = []
    stop = time.perf_counter() + 30

    def read():
        """Reads the task list repeatedly until the flood is over."""
        while time.perf_counter() < stop and not done:
            reply = api.get("/tasks/view-my-tasks", alice["token"])
            reads.append((reply.status, reply.ms))
            time.sleep(0.02)
        return None
    done = []

    def flood():
        """Sends the logins and marks the end."""
        statuses = [reply.status for reply in in_parallel(
            [lambda: api.login(f"{uuid.uuid4().hex}@test.local", "wrong") for _ in range(200)], 200)]
        done.append(True)
        return statuses
    results = in_parallel([flood, read, read, read], 4)
    odd = {status for status in results[0]} - {401, 429, 503}
    slow = percentile([ms for _, ms in reads], 0.95)
    suite.note(f"During 200 logins at once, 95% of task-list reads took under {slow:.0f} ms ({len(reads)} reads).")
    assert not odd, f"unexpected login statuses {odd}"
    assert all(status == 200 for status, _ in reads), "reads failed during the flood"
    assert slow < 500, f"95% of reads took under {slow:.0f} ms"


@case("Password overload", "The eleventh try in five minutes gives 429 with Retry-After")
def rate_limit():
    """Fails ten times, then tries the right and the wrong password."""
    email = add_users(1)[0]["email"]
    for _ in range(10):
        expect(api.login(email, "wrong"), 401, "invalid_credentials")
    for password in ("wrong", PASSWORD):
        reply = expect(api.login(email, password), 429, "rate_limited")
        assert 1 <= int(reply.headers["Retry-After"]) <= 300, reply.headers["Retry-After"]


@case("Password overload", "Retry-After can be read by the browser app")
def retry_after_readable():
    """Checks the CORS expose header on a real 429."""
    email = f"{uuid.uuid4().hex}@test.local"
    origin = {"Origin": "http://localhost:5174"}
    reply = [api.login(email, "wrong", headers=origin) for _ in range(11)][-1]
    assert reply.status == 429 and reply.headers.get("Access-Control-Allow-Origin") == origin["Origin"], reply
    exposed = reply.headers.get("Access-Control-Expose-Headers", "").lower()
    assert "retry-after" in exposed or exposed == "*", "Access-Control-Expose-Headers does not list Retry-After"


@case("Password overload", "Forwarding headers do not get around the limit")
def rate_limit_headers():
    """Changes the claimed address on every try."""
    email = f"{uuid.uuid4().hex}@test.local"
    statuses = []
    for number in range(14):
        address = f"10.1.2.{number}"
        statuses.append(api.login(email, "wrong", headers={
            "X-Forwarded-For": address, "X-Real-IP": address, "Forwarded": f"for={address}", "CF-Connecting-IP": address,
            "True-Client-IP": address, "X-Client-IP": address}).status)
    assert statuses == [401] * 10 + [429] * 4, statuses


@case("Password overload", "Writing the email differently does not get around the limit")
def rate_limit_spelling():
    """Changes case and spaces on every try."""
    name = "u" + uuid.uuid4().hex
    forms = [name, name.upper(), " " + name, name.title(), "\t" + name]
    statuses = [api.login(forms[n % 5] + "@test.local", "wrong").status for n in range(12)]
    assert statuses == [401] * 10 + [429] * 2, statuses


@case("Password overload", "Forty guesses at the same moment get at most ten checks")
def rate_limit_race():
    """Sends all guesses in parallel."""
    email = add_users(1)[0]["email"]
    statuses = [reply.status for reply in in_parallel([lambda: api.login(email, "wrong")] * 40, 40)]
    assert statuses.count(401) <= 10 and statuses.count(429) >= 30, {s: statuses.count(s) for s in set(statuses)}


@case("Password overload", "A good login clears the count")
def rate_limit_reset():
    """Fails nine times, signs in, and fails nine times again."""
    user = add_users(1)[0]
    for _ in range(2):
        for _ in range(9):
            expect(api.login(user["email"], "wrong"), 401)
        sign_in(user)


@case("Password overload", "One blocked account does not block others or reveal who exists")
def rate_limit_scope():
    """Blocks an unknown email and compares it with a blocked real one."""
    real, free = add_users(2)
    unknown = f"{uuid.uuid4().hex}@test.local"
    blocked = [[api.login(email, "wrong") for _ in range(11)][-1] for email in (real["email"], unknown)]
    same_answer(*blocked, "blocked answers for a real and an unknown email")
    expect(api.login(free["email"]), 200)


@case("Password overload", "One address trying many accounts is slowed down")
def password_spraying():
    """Tries one password on 60 accounts, which a limit per email alone never sees."""
    statuses = [reply.status for reply in in_parallel(
        [lambda: api.login(f"{uuid.uuid4().hex}@test.local", "Password1") for _ in range(60)], 8)]
    assert 429 in statuses, "60 failed logins from one address on 60 emails were never limited"


password_spraying.counts_address = True


@case("Password overload", "Unknown and known emails take the same time", alone=True)
def login_timing():
    """Compares medians of wrong logins."""
    known = add_users(20)
    first = statistics.median(api.login(user["email"], "wrong").ms for user in known)
    second = statistics.median(api.login(f"{uuid.uuid4().hex}@test.local", "wrong").ms for _ in known)
    suite.note(f"Wrong password: {first:.0f} ms. Unknown email: {second:.0f} ms.")
    assert abs(first - second) < 0.4 * max(first, second), f"known {first:.1f} ms, unknown {second:.1f} ms"


@case("Password overload", "Half-sent requests are closed within 35 seconds")
def slow_clients():
    """Holds one connection with half a body and one with half a header."""
    def hold(data):
        """Sends the data and returns how long the server kept the connection."""
        started = time.perf_counter()
        api.socket_send(data, wait=35)
        return time.perf_counter() - started
    body, header = in_parallel([
        lambda: hold(b"POST /auth/login HTTP/1.1\r\nHost: x\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: 100\r\n\r\n{"),
        lambda: hold(b"GET /health HTTP/1.1\r\nHost: x\r\nX-Slow: ")])
    assert body < 34.5, "half a body was held for over 34 seconds"
    assert header < 34.5, "half a header was held for over 34 seconds: idle connections can use up open files"


# ---- Roles

ADMIN_ROUTES = [
    ("GET /users", lambda: ("/users", None)),
    ("POST /tasks", lambda: ("/tasks", {"title": "Nope"})),
    ("GET /tasks", lambda: ("/tasks", None)),
    ("POST /tasks/assign", lambda: ("/tasks/assign", {"task_ids": [world.other], "assignee_email": alice["email"]})),
    ("POST /teams", lambda: ("/teams", {"name": uuid.uuid4().hex})),
    ("POST /teams/{id}/members", lambda: (f"/teams/{world.far_team}/members", {"user_ids": [alice["id"]]})),
    ("DELETE /teams/{id}/members/{user_id}", lambda: (f"/teams/{world.team}/members/{bob['id']}", None)),
    ("POST /boards", lambda: ("/boards", {"team_id": world.team, "name": uuid.uuid4().hex})),
    ("DELETE /tasks/{id}", lambda: (f"/tasks/{world.own}", None)),
    ("POST /tasks/{id}/links", lambda: (f"/tasks/{world.own}/links", {"target_id": world.own_child, "kind": "blocks"})),
    ("DELETE /tasks/{id}/links/{link_id}", lambda: (f"/tasks/{world.own}/links/{world.link}", None)),
    ("POST /invites", lambda: ("/invites", {"email": f"{uuid.uuid4().hex}@x.y", "full_name": "n", "role": "admin", "team_ids": []})),
    ("GET /invites", lambda: ("/invites", None)),
    ("DELETE /invites/{id}", lambda: (f"/invites/{uuid.uuid4()}", None)),
]
SIGNED_IN_ROUTES = [
    ("GET /auth/me", lambda: ("/auth/me", None)),
    ("PATCH /tasks/{id}", lambda: (f"/tasks/{world.own}", {"status": "todo"})),
    ("GET /tasks/view-my-tasks", lambda: ("/tasks/view-my-tasks", None)),
    ("GET /notifications", lambda: ("/notifications", None)),
    ("POST /notifications/read", lambda: ("/notifications/read", None)),
    ("GET /teams", lambda: ("/teams", None)),
    ("GET /teams/{id}/members", lambda: (f"/teams/{world.team}/members", None)),
    ("GET /boards", lambda: ("/boards", None)),
    ("GET /boards/{id}/tasks", lambda: (f"/boards/{world.board}/tasks", None)),
    ("GET /tasks/{id}", lambda: (f"/tasks/{world.own}", None)),
    ("POST /tasks/{id}/move", lambda: (f"/tasks/{world.own}/move", {"status": "todo"})),
    ("GET /reports/progress", lambda: ("/reports/progress", None)),
]


@cases("Roles", "Staff get 403", [(route, route, build, [route]) for route, build in ADMIN_ROUTES], needs=callable)
def staff_blocked(route, build):
    """Calls one admin route as staff."""
    path, body = build()
    expect(api.call(route.split()[0], path, body, alice["token"]), 403, "forbidden")


@cases("Roles", "No token gives 401", [(route, route, build, [route]) for route, build in ADMIN_ROUTES + SIGNED_IN_ROUTES], needs=callable)
def anonymous_blocked(route, build):
    """Calls one protected route without a token."""
    path, body = build()
    expect(api.call(route.split()[0], path, body), 401, "unauthorized")


@case("Roles", "Path and method tricks do not reach admin routes")
def path_tricks():
    """Tries common ways around route checks as staff."""
    for path in ("/users/", "//users", "/USERS", "/tasks/../users", "/tasks/%2e%2e/users", "/users%2f", "/users;x=1", "/users?role=admin", "/./users"):
        reply = api.get(path, alice["token"])
        assert reply.status in (400, 403, 404), f"{path}: {reply}"
    for header in ("X-HTTP-Method-Override", "X-Method-Override"):
        assert api.get("/tasks", alice["token"], headers={header: "POST"}).status == 403
    for header in ("X-Original-URL", "X-Rewrite-URL"):
        assert "users" not in (api.get("/auth/me", alice["token"], headers={header: "/users"}).json or {})


@case("Roles", "Staff edits of another person's task look like an unknown ID")
def foreign_patch():
    """Compares answers for a real and an unknown task."""
    for body in ({"status": "done"}, {"title": "x"}, {"status": "done", "title": "x"}):
        for target in (world.other, world.free, world.far):
            same_answer(expect(api.patch(f"/tasks/{target}", body, alice["token"]), 404, "not_found"),
                        api.patch(f"/tasks/{uuid.uuid4()}", body, alice["token"]), "answers")
    assert scalar(f"SELECT status FROM tasks WHERE id='{world.other}'") == "todo"


@case("Roles", "Staff reads of another person's task look like an unknown ID", ["GET /tasks/{id}"])
def foreign_read():
    """Compares answers for a real and an unknown task."""
    for target in (world.other, world.free, world.far, world.hidden_parent, world.hidden_child):
        same_answer(expect(api.get(f"/tasks/{target}", alice["token"]), 404, "not_found"),
                    api.get(f"/tasks/{uuid.uuid4()}", alice["token"]), "answers")


@case("Roles", "Staff moves of another person's task look like an unknown ID", [MOVE])
def foreign_move():
    """Compares answers for a real and an unknown task."""
    for body in ({"status": "done"}, {"status": "todo", "after_id": world.own}):
        same_answer(expect(api.post(f"/tasks/{world.other}/move", body, alice["token"]), 404, "not_found"),
                    api.post(f"/tasks/{uuid.uuid4()}/move", body, alice["token"]), "answers")


@case("Roles", "Move neighbours do not reveal other people's tasks", [MOVE])
def foreign_neighbour():
    """Compares a hidden neighbour on the same board, one on another board, and an unknown ID."""
    def tried(neighbour):
        """Moves Alice's task next to the neighbour."""
        return api.post(f"/tasks/{world.own}/move", {"status": "todo", "after_id": neighbour}, alice["token"])
    unknown = tried(str(uuid.uuid4()))
    assert unknown.status in (400, 404, 409), unknown
    for target in (world.other, world.far):
        same_answer(tried(target), unknown, "answers for a hidden and an unknown neighbour")


@case("Roles", "Staff details hide the parent, subtasks and links of other people", ["GET /tasks/{id}"])
def hidden_relations():
    """Reads Alice's tasks that touch Bob's."""
    child = expect(api.get(f"/tasks/{world.own_child}", alice["token"]), 200).json
    parent = expect(api.get(f"/tasks/{world.own_parent}", alice["token"]), 200).json
    linked = expect(api.get(f"/tasks/{world.own}", alice["token"]), 200).json
    assert child["parent"] is None, "parent of another person is shown"
    assert parent["subtasks"] == [] and linked["links"] == [], "subtask or link of another person is shown"


@case("Roles", "Staff task fields hide the hidden parent's ID and subtask counts", ["GET /tasks/{id}", "GET /boards/{id}/tasks"])
def hidden_fields():
    """Checks parent_id and the subtask counts in details, the board and an edit."""
    board = expect(api.get(f"/boards/{world.board}/tasks", alice["token"]), 200).json["tasks"]
    rows = {row["id"]: row for row in board}
    child = [rows[world.own_child], expect(api.get(f"/tasks/{world.own_child}", alice["token"]), 200).json["task"],
             expect(api.patch(f"/tasks/{world.own_child}", {"status": "todo"}, alice["token"]), 200).json]
    parent = [rows[world.own_parent], expect(api.get(f"/tasks/{world.own_parent}", alice["token"]), 200).json["task"]]
    problems = []
    if any(row["parent_id"] for row in child):
        problems.append("parent_id shows a hidden task's ID")
    if any(row["subtask_count"] or row["subtasks_done"] for row in parent):
        problems.append("subtask counts include hidden subtasks")
    assert not problems, "; ".join(problems)


@case("Roles", "Staff see only their own tasks on a board, with any filter", ["GET /boards/{id}/tasks"])
def board_scope():
    """Reads the shared board with and without another person's email."""
    path = f"/boards/{world.board}/tasks"
    reply = expect(api.get(path, alice["token"]), 200)
    assert {row["assigned_to"] for row in reply.json["tasks"]} == {alice["email"]}
    filtered = api.get(f"{path}?assignee_email={bob['email']}", alice["token"])
    assert filtered.status in (400, 403) or filtered.json["tasks"] == [], filtered
    assert bob["email"].encode() not in reply.raw + filtered.raw and b"bob-only-secret" not in reply.raw


@case("Roles", "Teams and boards of others look like unknown IDs", ["GET /boards/{id}/tasks", "GET /teams/{id}/members", "GET /boards", "GET /reports/progress"])
def foreign_places():
    """Compares answers for a real and an unknown team or board."""
    for path, real in (("/boards/{}/tasks", world.far_board), ("/teams/{}/members", world.far_team),
                       ("/boards?team_id={}", world.far_team), ("/reports/progress?team_id={}", world.far_team),
                       ("/reports/progress?board_id={}", world.far_board)):
        first, second = (api.get(path.format(identity), alice["token"]) for identity in (real, str(uuid.uuid4())))
        same_answer(first, second, path)
        assert bob["email"].encode() not in first.raw, f"{path} shows Bob"


@case("Roles", "Staff lists hold only their own teams and boards", ["GET /teams", "GET /boards"])
def own_places():
    """Reads both lists."""
    teams = {row["id"] for row in expect(api.get("/teams", alice["token"]), 200).json["teams"]}
    boards = {row["id"] for row in expect(api.get("/boards", alice["token"]), 200).json["boards"]}
    assert teams == {GENERAL_ID, world.team}, teams
    assert world.far_board not in boards and world.board in boards


@case("Roles", "Staff reports count only their own tasks", ["GET /reports/progress"])
def report_scope():
    """Compares the numbers with the database."""
    for query in ("", f"?board_id={world.board}", f"?team_id={world.team}"):
        body = expect(api.get("/reports/progress" + query, alice["token"]), 200).json
        assert body["total"] == int(scalar(f"SELECT count(*) FROM tasks WHERE assigned_to_id='{alice['id']}'")), body["total"]
        assert {row["email"] for row in body["by_assignee"]} == {alice["email"]}, body["by_assignee"]
        assert sum(row["created"] for row in body["daily"]) <= body["total"]


@case("Roles", "Asking for another person's list or messages has no effect")
def list_override():
    """Adds user parameters to personal routes."""
    for extra in (f"?user_id={bob['id']}", f"?email={bob['email']}", f"?assigned_to={bob['email']}", "?role=admin"):
        body = expect(api.get("/tasks/view-my-tasks" + extra, alice["token"]), 200).json
        assert body["user"]["email"] == alice["email"] and all(row["assigned_to"] == alice["email"] for row in body["tasks"])
        assert b"bob-note" not in expect(api.get("/notifications" + extra, alice["token"]), 200).raw
    before = scalar(f"SELECT count(*) FROM notifications WHERE user_id='{bob['id']}' AND read_at IS NULL")
    expect(api.post("/notifications/read", {"user_id": bob["id"]}, alice["token"]), 204)
    assert scalar(f"SELECT count(*) FROM notifications WHERE user_id='{bob['id']}' AND read_at IS NULL") == before


@case("Roles", "Extra fields in bodies cannot change owner, assignee or role")
def mass_assignment():
    """Adds protected fields to several requests."""
    extra = {"id": str(uuid.uuid4()), "role": "admin", "created_by_id": bob["id"], "assigned_to_id": alice["id"],
             "assigned_to": alice["email"], "completed_at": "2020-01-01T00:00:00Z", "position": -1, "created_at": "2020-01-01T00:00:00Z"}
    reply = api.post("/tasks", {"title": "Extra", **extra}, admin["token"])
    if reply.status == 201:
        row = sql(f"SELECT created_by_id, assigned_to_id IS NULL, created_at > now() - interval '1 hour', completed_at IS NULL FROM tasks WHERE id='{reply.json['id']}'")[0]
        assert reply.json["id"] != extra["id"] and row == [admin["id"], "t", "t", "t"], row
    else:
        expect(reply, 400)
    before = sql(f"SELECT created_by_id, assigned_to_id, title FROM tasks WHERE id='{world.own}'")
    reply = api.patch(f"/tasks/{world.own}", {"status": "todo", **extra}, alice["token"])
    assert reply.status in (200, 400, 403), reply
    api.patch(f"/tasks/{world.other}", {"status": "todo", **extra}, alice["token"])
    assert before == sql(f"SELECT created_by_id, assigned_to_id, title FROM tasks WHERE id='{world.own}'")
    assert scalar(f"SELECT assigned_to_id FROM tasks WHERE id='{world.other}'") == bob["id"]
    user = add_users(1)[0]
    challenge, code = start_login(user)
    reply = api.post(VERIFY, {"login_challenge_id": challenge, "code": code, "role": "admin", "user_id": admin["id"]})
    assert reply.status == 400 or (reply.json["user"]["role"], reply.json["user"]["id"]) == ("staff", user["id"]), reply


@case("Roles", "Losing a task ends access at once, also in the cache")
def lost_task():
    """Gives a user's task to someone else and retries every way to see it."""
    first, second = add_users(2)
    identity, statement = task_sql(admin["id"], first["id"])
    sql(statement)
    for _ in range(2):
        assert expect(api.get("/tasks/view-my-tasks", first["token"]), 200).json["summary"]["total_assigned_tasks"] == 1
    expect(api.post("/tasks/assign", {"task_ids": [identity], "assignee_email": second["email"]}, admin["token"]), 200)
    assert expect(api.get("/tasks/view-my-tasks", first["token"]), 200).json["tasks"] == []
    expect(api.patch(f"/tasks/{identity}", {"status": "done"}, first["token"]), 404)


@case("Roles", "User and invite lists contain no hashes or tokens", ["GET /invites"])
def list_secrets():
    """Reads both lists as admin."""
    token = invite()["token"]
    users, invites = (expect(api.get(path, admin["token"]), 200) for path in ("/users", "/invites"))
    assert {key for row in users.json["users"] for key in row} == {"id", "full_name", "email", "role"}
    assert {key for row in invites.json["invites"] for key in row} == {"id", "email", "full_name", "role", "expires_at"}
    assert token.encode() not in invites.raw and b"$argon2" not in users.raw + invites.raw


# ---- Access tokens

SAMPLE_KEY = "local-only-change-me-0123456789abcdef0123456789"
FORGERIES = {
    "alg none, no signature": lambda claims, good: make_jwt(claims, header={"alg": "none"}, signature=""),
    "alg None in mixed case": lambda claims, good: make_jwt(claims, header={"alg": "nOnE"}, signature=""),
    "alg none, old signature": lambda claims, good: make_jwt(claims, header={"alg": "none"}, signature=good.split(".")[2]),
    "no alg": lambda claims, good: make_jwt(claims, header={"typ": "JWT"}),
    "HS512 with the right key": lambda claims, good: make_jwt(claims, header={"alg": "HS512"}),
    "HS384 with the right key": lambda claims, good: make_jwt(claims, header={"alg": "HS384"}),
    "RS256 header": lambda claims, good: make_jwt(claims, header={"alg": "RS256"}),
    "wrong key": lambda claims, good: make_jwt(claims, secret="0123456789abcdef" * 4),
    "empty key": lambda claims, good: make_jwt(claims, secret=""),
    "sample key from .env.example": lambda claims, good: make_jwt(claims, secret=SAMPLE_KEY),
    "staff token with the admin's claims": lambda claims, good: ".".join(good.split(".")[:2] + [alice["token"].split(".")[2]]),
    "expired": lambda claims, good: make_jwt({**claims, "exp": int(time.time()) - 5}),
    "no expiry": lambda claims, good: make_jwt({key: value for key, value in claims.items() if key != "exp"}),
    "text as user ID": lambda claims, good: make_jwt({**claims, "sub": "admin"}),
    "wrong issuer": lambda claims, good: make_jwt({**without(claims, "iss"), "iss": "evil"}),
    "no issuer": lambda claims, good: make_jwt(without(claims, "iss")),
    "wrong audience": lambda claims, good: make_jwt({**without(claims, "aud"), "aud": "evil"}),
    "no audience": lambda claims, good: make_jwt(without(claims, "aud")),
    "wrong token type": lambda claims, good: make_jwt({**claims, type_claim(claims): "refresh"}),
    "no token type": lambda claims, good: make_jwt(without(claims, type_claim(claims))),
    "unknown session ID": lambda claims, good: make_jwt({**claims, session_claim(claims): str(uuid.uuid4())}),
    "no session ID": lambda claims, good: make_jwt(without(claims, session_claim(claims))),
    "another user's session ID": lambda claims, good: make_jwt({**claims, session_claim(claims): jwt_part(alice["token"], 1)[session_claim(claims)]}),
    "signature cut": lambda claims, good: good[:-4],
    "two parts": lambda claims, good: good.rsplit(".", 1)[0],
    "empty parts": lambda claims, good: "..",
    "60 KB of text": lambda claims, good: "a" * 60_000,
}


def need_sessions():
    """Stops the case with 'not available' while the session tokens of the contract are missing."""
    if not suite.has("POST /auth/refresh"):
        raise Unavailable("issuer, audience, type and session in the access token")


def without(claims, name):
    """Returns the claims without one of them, which must be there to begin with."""
    need_sessions()
    assert name in claims, f"the access token has no {name} claim"
    return {key: value for key, value in claims.items() if key != name}


def type_claim(claims):
    """Returns the name of the claim holding the token type."""
    need_sessions()
    found = [name for name in ("typ", "type", "token_type", "token_use") if name in claims]
    assert found, f"the access token has no type claim: {sorted(claims)}"
    return found[0]


def session_claim(claims):
    """Returns the name of the claim holding the session ID."""
    need_sessions()
    found = [name for name in ("sid", "session_id", "session", "jti") if name in claims]
    assert found, f"the access token has no session claim: {sorted(claims)}"
    return found[0]


@case("Access tokens", "Check of the test itself: an unchanged token signed again is accepted")
def forgery_control():
    """Shows that the forged tokens fail because of the change, not because of how they are built."""
    expect(api.get("/users", make_jwt(jwt_part(admin["token"], 1), header=jwt_part(admin["token"], 0))), 200)


@cases("Access tokens", "Refused", [(name, name) for name in FORGERIES])
def forged_token(name):
    """Sends one bad token to an admin and a personal route."""
    token = FORGERIES[name](jwt_part(admin["token"], 1), admin["token"])
    for path in ("/users", "/tasks/view-my-tasks"):
        reply = api.get(path, token)
        assert reply.status == 401 or (reply.status == 431 and len(token) > 50_000), f"{name}: {reply}"


@case("Access tokens", "The token lasts 15 minutes and holds nothing private")
def token_contents():
    """Reads the claims of a real token."""
    claims = jwt_part(admin["token"], 1)
    assert claims["exp"] - claims["iat"] == 900, claims["exp"] - claims["iat"]
    assert not [name for name in claims if "pass" in name or "hash" in name or "secret" in name], sorted(claims)


@case("Access tokens", "Only the bearer scheme in the header works")
def token_places():
    """Puts a valid token in other places."""
    token = admin["token"]
    for headers in ({"Authorization": token}, {"Authorization": f"Basic {token}"}, {"Cookie": f"access_token={token}"},
                    {"Cookie": f"taskapp_refresh={token}"}, {"Authorization": ""}):
        expect(api.get("/users", headers=headers), 401, "unauthorized")
    expect(api.get(f"/users?access_token={token}"), 401, "unauthorized")


def token_probe(user, expected, admin_only):
    """Calls every existing route family with the user's token and lists those with another status."""
    calls = [("GET", "/users", None), ("GET", "/tasks", None), ("POST", "/tasks", {"title": "Ghost"}),
             ("PATCH", f"/tasks/{world.free}", {"priority": "low"}),
             ("POST", "/tasks/assign", {"task_ids": [world.free], "assignee_email": "admin@example.com"})]
    if not admin_only:
        calls += [("GET", "/auth/me", None), ("GET", "/tasks/view-my-tasks", None), ("GET", "/notifications", None)]
    for route, path, body in (("GET /invites", "/invites", None), ("POST /teams", "/teams", {"name": uuid.uuid4().hex}),
                              ("DELETE /tasks/{id}", f"/tasks/{uuid.uuid4()}", None)):
        if suite.has(route):
            calls.append((route.split()[0], path, body))
    results = [(f"{method} {path.replace(world.free, '{id}')[:30]}", api.call(method, path, body, user["token"]).status) for method, path, body in calls]
    return [f"{name} gave {status}" for name, status in results if status not in expected]


@case("Access tokens", "A removed admin's token stops working at once")
def deleted_user():
    """Signs in, removes the user from the database, and keeps using the token."""
    user = add_users(1, "admin")[0]
    assert user["token"]
    sql(f"DELETE FROM users WHERE id='{user['id']}'")
    wrong = token_probe(user, (401,), admin_only=False)
    assert not wrong, "a removed admin still gets in: " + ", ".join(wrong)


@case("Access tokens", "An admin changed to staff loses admin rights at once")
def demoted_admin():
    """Changes the stored role and keeps using the old token."""
    user = add_users(1, "admin")[0]
    assert user["token"]
    sql(f"UPDATE users SET role='staff' WHERE id='{user['id']}'")
    wrong = token_probe(user, (401, 403, 404), admin_only=True)
    assert not wrong, "the old role still works: " + ", ".join(wrong)


# ---- Two-factor login

def answer(challenge, code, server_api=None):
    """Sends a code. Remembers any issued tokens for the log check."""
    reply = (server_api or api).post(VERIFY, {"login_challenge_id": challenge, "code": code})
    if reply.status == 200:
        Session(reply)
    return reply


def other_code(code, step=1):
    """Returns a different six-digit code."""
    return f"{(int(code) + step) % 1_000_000:06}"


@case("Two-factor login", "Login never returns a token, a code or a cookie, whatever is sent")
def no_token_early():
    """Adds fields, headers and query values that might skip the second step."""
    extras = [{}, {"two_factor": False}, {"two_factor_enabled": False, "skip_2fa": True}, {"code": "000000"}, {"role": "admin"},
              {"trusted": True, "remember_me": True}, {"login_challenge_id": str(uuid.uuid4()), "code": "123456"}]
    headers = [{}, {"X-Skip-2FA": "true"}, {"X-Two-Factor-Enabled": "false"}, {"X-Forwarded-For": "127.0.0.1"}, {"X-App-Env": "development"},
               {"Authorization": f"Bearer {admin['token']}"}, {"Cookie": "two_factor=false; trusted_device=1"}]
    users = add_users(len(extras))
    for user, extra, header in zip(users, extras, headers):
        reply = api.post(LOGIN_ROUTE + "?two_factor=false", {"email": user["email"], "password": PASSWORD, **extra}, headers=header)
        if reply.status == 400:
            continue
        expect(reply, 200)
        code = api.get(f"/dev/email-logs/latest?email={user['email']}").json["code"]
        assert set(reply.json) == {"login_challenge_id", "expires_in_seconds", "message"}, reply
        assert code not in reply.json["message"] and code not in str(reply.headers) and "eyJ" not in str(reply.raw), reply
        assert reply.headers.get("Set-Cookie") is None, "login sets a cookie"


@case("Two-factor login", "The old TWO_FACTOR_ENABLED=false setting does not turn the code off")
def no_off_switch():
    """Starts development and production servers with the old setting."""
    user, other = add_users(2)
    for port, person, change in ((8097, user, {}), (8098, other, {"APP_ENV": "production"})):
        server = Server(port, TWO_FACTOR_ENABLED="false", **change).launch()
        try:
            for _ in range(50):
                if server.process.poll() is not None:
                    break
                try:
                    if server.api.get("/health").status == 200:
                        break
                except OSError:
                    time.sleep(0.1)
            if server.process.poll() is None:
                body = expect(server.api.login(person["email"]), 200).json
                assert "access_token" not in body and "login_challenge_id" in body, f"login on port {port} returned a token"
        finally:
            server.stop()


@case("Two-factor login", "A challenge ID or refresh token is not a Bearer token")
def wrong_bearer():
    """Uses both as access tokens."""
    user = add_users(1)[0]
    challenge, code = start_login(user)
    expect(api.get("/auth/me", challenge), 401, "unauthorized")
    session = Session(expect(answer(challenge, code), 200))
    if session.refresh is None:
        raise Unavailable("refresh tokens")
    expect(api.get("/auth/me", session.refresh), 401, "unauthorized")


@case("Two-factor login", "The right code works once, and a second use fails")
def code_reuse():
    """Uses one code twice."""
    challenge, code = start_login(add_users(1)[0])
    token = expect(answer(challenge, code), 200).json["access_token"]
    expect(api.get("/auth/me", token), 200)
    expect(answer(challenge, code), 401, "invalid_code")


@case("Two-factor login", "Five wrong guesses lock the challenge")
def code_guesses():
    """Guesses wrong five times, then sends the right code."""
    challenge, code = start_login(add_users(1)[0])
    for step in range(1, 6):
        expect(answer(challenge, other_code(code, step)), 401, "invalid_code")
    expect(answer(challenge, code), 401, "invalid_code")


@case("Two-factor login", "Forty guesses at the same moment count as at most five")
def code_guess_race():
    """Sends wrong guesses in parallel, then the right code."""
    challenge, code = start_login(add_users(1)[0])
    replies = in_parallel([lambda step=step: answer(challenge, other_code(code, step)) for step in range(1, 41)], 40)
    assert {reply.status for reply in replies} <= {401, 429}, {reply.status for reply in replies}
    assert int(scalar(f"SELECT attempts FROM login_challenges WHERE id='{challenge}'")) <= 5
    expect(answer(challenge, code), (401, 429))


@case("Two-factor login", "Twenty uses of the right code at the same moment give one token")
def code_race():
    """Sends the right code in parallel."""
    challenge, code = start_login(add_users(1)[0])
    statuses = [reply.status for reply in in_parallel([lambda: answer(challenge, code)] * 20, 20)]
    assert statuses.count(200) == 1 and set(statuses) <= {200, 401, 429}, statuses


@case("Two-factor login", "A new login cancels the earlier challenge", HAS_REFRESH)
def code_cancelled():
    """Logs in twice and uses the first code, then the second."""
    user = add_users(1)[0]
    first, second = start_login(user), start_login(user)
    expect(answer(*first), 401, "invalid_code")
    expect(answer(*second), 200)


@case("Two-factor login", "Wrong codes are limited to 10 in 15 minutes per person, across new challenges", HAS_REFRESH)
def code_restart():
    """Repeats login and five wrong guesses, then tries the right code."""
    user = add_users(1)[0]
    guesses, refused = 0, None
    for _ in range(4):
        reply = api.login(user["email"])
        if reply.status == 429:
            refused = reply
            break
        challenge = expect(reply, 200).json["login_challenge_id"]
        for number in range(5):
            reply = answer(challenge, f"{number:06}")
            guesses += reply.status == 401
            refused = reply if reply.status == 429 else refused
    suite.note(f"With a stolen password, one address got {guesses} code guesses checked before being blocked.")
    assert refused is not None and guesses <= 10, f"{guesses} wrong codes were checked, and 429 was {'' if refused else 'never '}sent"
    expect(refused, 429, "rate_limited")
    assert 1 <= int(refused.headers["Retry-After"]) <= 900, refused.headers["Retry-After"]
    reply = api.login(user["email"])
    if reply.status == 200:
        code = api.get(f"/dev/email-logs/latest?email={user['email']}").json["code"]
        expect(answer(reply.json["login_challenge_id"], code), 429, "rate_limited")


@case("Two-factor login", "Parallel challenges and guesses stay within the 10 per person", HAS_REFRESH)
def code_restart_race():
    """Sends 60 wrong codes over three quick logins in parallel and counts the checked ones."""
    user = add_users(1)[0]
    checked = 0
    for _ in range(3):
        reply = api.login(user["email"])
        if reply.status == 429:
            break
        challenge = reply.json["login_challenge_id"]
        in_parallel([lambda n=n: answer(challenge, f"{n:06}") for n in range(20)], 20)
        checked += int(scalar(f"SELECT attempts FROM login_challenges WHERE id='{challenge}'"))
    assert checked <= 10, f"{checked} wrong codes were checked against real challenges"


@case("Two-factor login", "Wrong codes for one person do not block another")
def code_limit_scope():
    """Uses up one person's guesses and signs in as someone else."""
    first, second = add_users(2)
    for _ in range(3):
        reply = api.login(first["email"])
        if reply.status == 200:
            for number in range(5):
                answer(reply.json["login_challenge_id"], f"{number:06}")
    assert second["token"]


@case("Two-factor login", "A code from another user's challenge fails")
def code_swapped():
    """Crosses the codes of two people."""
    first, second = (start_login(user) for user in add_users(2))
    if first[1] != second[1]:
        expect(answer(first[0], second[1]), 401, "invalid_code")
        expect(answer(second[0], first[1]), 401, "invalid_code")


@case("Two-factor login", "Wrong, unknown, expired, used and cancelled challenges look the same", HAS_REFRESH)
def code_answers():
    """Compares all refusals."""
    users = add_users(4)
    (wrong, code), expired, used, cancelled = (start_login(user) for user in users)
    sql(f"UPDATE login_challenges SET expires_at = now() - interval '1 second' WHERE id='{expired[0]}'")
    expect(answer(*used), 200)
    start_login(users[3])
    unknown = expect(answer(str(uuid.uuid4()), "123456"), 401, "invalid_code")
    for name, reply in (("wrong", answer(wrong, other_code(code))), ("expired", answer(*expired)),
                        ("used", answer(*used)), ("cancelled", answer(*cancelled))):
        same_answer(reply, unknown, f"answers for a {name} and an unknown challenge")


@case("Two-factor login", "The database holds no readable code")
def code_storage():
    """Looks for the code in the challenge and email rows."""
    challenge, code = start_login(add_users(1)[0])
    rows = sql(f"SELECT encode(code_hash,'escape'), encode(code_hash,'hex') FROM login_challenges WHERE id='{challenge}'") \
        + sql(f"SELECT subject, to_email FROM email_logs WHERE login_challenge_id='{challenge}'")
    assert not [value for row in rows for value in row if code in value and len(value) < 64], rows


# ---- Refresh tokens

GOOD_ORIGIN = "http://localhost:5174"


def with_cookie(value, **headers):
    """Returns headers carrying the refresh cookie. Underscores in names become dashes."""
    return {"Cookie": f"taskapp_refresh={value}", **{name.replace("_", "-"): text for name, text in headers.items()}}


def refresh(value, server_api=None, **headers):
    """Sends the refresh cookie and remembers any new tokens."""
    reply = (server_api or api).post(REFRESH, headers=with_cookie(value, **headers))
    if reply.status == 200:
        Session(reply)
    return reply


def new_session():
    """Signs a new user in and returns (user, Session)."""
    user = add_users(1)[0]
    return user, sign_in(user)


def cookie_flags(reply):
    """Returns the attributes of the refresh cookie as a dictionary with lowercase names."""
    line = next(line for line in reply.headers.get_all("Set-Cookie") or [] if line.startswith("taskapp_refresh="))
    parts = [part.strip().partition("=") for part in line.split(";")[1:]]
    return {name.lower(): value for name, _, value in parts}


def is_cleared(reply):
    """Reports whether the reply removes the refresh cookie."""
    if refresh_cookie(reply) is None:
        return False
    flags = cookie_flags(reply)
    return flags.get("max-age") == "0" or "1970" in flags.get("expires", "")


def expiry_columns():
    """Returns (table, column) pairs that hold the end of a session or refresh token."""
    return sql("SELECT table_name, column_name FROM information_schema.columns WHERE table_schema='public' "
               "AND data_type LIKE 'timestamp%' AND column_name LIKE '%expires%' AND (table_name LIKE '%session%' OR table_name LIKE '%refresh%')")


def user_rows(table, user):
    """Returns a SQL condition selecting the user's rows, directly or through their sessions."""
    columns = {row[0] for row in sql(f"SELECT column_name FROM information_schema.columns WHERE table_schema='public' AND table_name='{table}'")}
    if "user_id" in columns:
        return f"user_id = '{user['id']}'"
    parent = next(row[0] for row in sql("SELECT table_name FROM information_schema.columns WHERE table_schema='public' AND column_name='user_id' AND table_name LIKE '%session%'"))
    return f"session_id IN (SELECT id FROM {parent} WHERE user_id = '{user['id']}')"


@case("Refresh tokens", "Each refresh replaces the token, and the new pair works", HAS_REFRESH)
def refresh_rotation():
    """Refreshes three times in a row."""
    _, session = new_session()
    seen = {session.refresh}
    for _ in range(3):
        session = Session(expect(refresh(session.refresh), 200))
        assert session.refresh and session.refresh not in seen, "the refresh token was not replaced"
        seen.add(session.refresh)
        expect(api.get("/auth/me", session.access), 200)


@case("Refresh tokens", "Reusing an old token after 10 seconds ends the session and its access tokens", HAS_REFRESH)
def refresh_reuse():
    """Uses a stolen old token late and then tries everything from that session."""
    _, first = new_session()
    second = Session(expect(refresh(first.refresh), 200))
    time.sleep(11)
    expect(api.get("/auth/me", second.access), 200)
    reply = expect(refresh(first.refresh), 401, "unauthorized")
    assert is_cleared(reply), "the cookie is not cleared"
    expect(refresh(second.refresh), 401, "unauthorized")
    for token in (first.access, second.access):
        expect(api.get("/auth/me", token), 401, "unauthorized")


@case("Refresh tokens", "Repeating a refresh within 10 seconds works and does not end the session", HAS_REFRESH)
def refresh_repeat():
    """Sends the same token twice in a row."""
    _, first = new_session()
    second = Session(expect(refresh(first.refresh), 200))
    third = Session(expect(refresh(first.refresh), 200))
    for token in (second.access, third.access):
        expect(api.get("/auth/me", token), 200)


@case("Refresh tokens", "Ten refreshes at the same moment do not leave two lasting sessions", HAS_REFRESH)
def refresh_race():
    """Refreshes in parallel, waits, and counts how many of the new tokens still lead to a session."""
    _, first = new_session()
    replies = in_parallel([lambda: refresh(first.refresh)] * 10, 10)
    assert {reply.status for reply in replies} <= {200, 401} and any(reply.status == 200 for reply in replies), replies
    tokens = {refresh_cookie(reply) for reply in replies if reply.status == 200}
    time.sleep(11)
    alive = [refresh_cookie(reply) for reply in map(refresh, tokens) if reply.status == 200]
    lasting = [reply for reply in map(refresh, alive) if reply.status == 200]
    suite.note(f"Ten refreshes at once gave {len(tokens)} new tokens. {len(alive)} worked later and {len(lasting)} after that.")
    assert len(lasting) <= 1, f"{len(lasting)} independent refresh tokens keep working from one sign-in"


@case("Refresh tokens", "Signing out ends every token of that session, also ones from parallel refreshes", HAS_REFRESH)
def logout_ends_session():
    """Signs out one of two sessions of the same person."""
    user, session = new_session()
    other = sign_in(user)
    copies = [Session(reply) for reply in in_parallel([lambda: refresh(session.refresh)] * 4, 4) if reply.status == 200]
    reply = expect(api.post(LOGOUT, headers=with_cookie(copies[0].refresh)), 204)
    assert is_cleared(reply), "the cookie is not cleared"
    for copy in [session, *copies]:
        expect(api.get("/auth/me", copy.access), 401, "unauthorized")
        expect(refresh(copy.refresh), 401, "unauthorized")
    expect(api.get("/auth/me", other.access), 200)
    expect(refresh(other.refresh), 200)


@case("Refresh tokens", "Refreshing does not extend the 7 days", HAS_REFRESH)
def refresh_limit():
    """Compares the stored end and the cookie age around a refresh one day into the session."""
    user, session = new_session()
    columns = expiry_columns()
    assert columns, "no expiry column found"

    def ends():
        """Returns the latest stored end as seconds from now."""
        return max(float(scalar(f"SELECT extract(epoch FROM max({column}) - now()) FROM {table} WHERE {user_rows(table, user)}")) for table, column in columns)
    assert abs(ends() - 604_800) < 60, f"the session ends in {ends():.0f} seconds"
    for table, column in columns:
        sql(f"UPDATE {table} SET {column} = {column} - interval '1 day' WHERE {user_rows(table, user)}")
    reply = expect(refresh(session.refresh), 200)
    assert ends() < 518_500, f"after a refresh the session ends in {ends():.0f} seconds"
    age = int(cookie_flags(reply).get("max-age", 0))
    assert 0 < age <= 518_500, f"the cookie lasts {age} seconds after one day"


@case("Refresh tokens", "An expired session is refused", HAS_REFRESH)
def refresh_expired():
    """Moves the end into the past."""
    user, session = new_session()
    for table, column in expiry_columns():
        sql(f"UPDATE {table} SET {column} = now() - interval '1 second' WHERE {user_rows(table, user)}")
    assert is_cleared(expect(refresh(session.refresh), 401, "unauthorized")), "the cookie is not cleared"


@case("Refresh tokens", "Missing, unknown, odd and repeated cookies give 401 and clear the cookie", HAS_REFRESH)
def refresh_bad_cookies():
    """Sends cookies that cannot be right."""
    _, session = new_session()
    for headers in ({}, with_cookie(""), with_cookie("A" * 43), with_cookie("' OR 1=1 --"), with_cookie("x" * 7000),
                    with_cookie(session.access), with_cookie("%00%ff"), {"Cookie": f"refresh={session.refresh}"}):
        reply = expect(api.post(REFRESH, headers=headers), 401, "unauthorized")
        assert is_cleared(reply), f"the cookie is not cleared for {str(headers)[:60]}"
    expect(api.post(REFRESH + "?taskapp_refresh=" + session.refresh, {"refresh_token": session.refresh}), 401, "unauthorized")


@case("Refresh tokens", "The database holds only hashes", HAS_REFRESH)
def refresh_storage():
    """Searches every table for the tokens, also as hex."""
    _, session = new_session()
    after = Session(expect(refresh(session.refresh), 200))
    assert len(session.refresh) >= 43, "the token has fewer than 256 bits"
    tables = [row[0] for row in sql("SELECT table_name FROM information_schema.tables WHERE table_schema='public' AND table_type='BASE TABLE'")]
    for value in (session.refresh, after.refresh, session.access, after.access):
        for text in (value, value.encode().hex()):
            query = " UNION ALL ".join(f"SELECT '{table}' WHERE EXISTS (SELECT 1 FROM {table} t WHERE t::text LIKE '%{text}%')" for table in tables)
            found = sql(query)
            assert not found, f"a token is readable in {found}"


@case("Refresh tokens", "A removed user cannot refresh, and a changed role shows at once", HAS_REFRESH)
def refresh_user_changes():
    """Changes one stored user and removes another."""
    promoted, session = new_session()
    sql(f"UPDATE users SET role='admin' WHERE id='{promoted['id']}'")
    assert expect(refresh(session.refresh), 200).json["user"]["role"] == "admin"
    removed, session = new_session()
    sql(f"DELETE FROM users WHERE id='{removed['id']}'")
    expect(refresh(session.refresh), 401, "unauthorized")


@case("Refresh tokens", "Cookie flags in development", HAS_REFRESH)
def cookie_development():
    """Checks the flags after sign-in, refresh and sign-out."""
    user = add_users(1)[0]
    signed_in = expect(answer(*start_login(user)), 200)
    refreshed = expect(refresh(refresh_cookie(signed_in)), 200)
    signed_out = expect(api.post(LOGOUT, headers=with_cookie(refresh_cookie(refreshed))), 204)
    for reply in (signed_in, refreshed, signed_out):
        flags = cookie_flags(reply)
        assert "httponly" in flags and flags.get("samesite") == "Strict" and flags.get("path") == "/auth", flags
        assert "secure" not in flags and "domain" not in flags, flags
    assert abs(int(cookie_flags(signed_in)["max-age"]) - 604_800) <= 5, cookie_flags(signed_in)


@case("Refresh tokens", "The cookie is Secure outside development", HAS_REFRESH)
def cookie_production():
    """Refreshes a session on the production server."""
    _, session = new_session()
    reply = expect(refresh(session.refresh, production.api), 200)
    signed_out = expect(production.api.post(LOGOUT, headers=with_cookie(refresh_cookie(reply))), 204)
    for answered in (reply, signed_out):
        flags = cookie_flags(answered)
        assert "secure" in flags and "httponly" in flags and flags.get("samesite") == "Strict" and flags.get("path") == "/auth", flags


@case("Refresh tokens", "Refresh and sign-out from a foreign site are refused and change nothing", HAS_REFRESH)
def cross_site():
    """Sends the cookie with foreign origins, then with allowed ones."""
    _, session = new_session()
    for origin in ("http://evil.example", "null", "http://localhost:5174.evil.example", "https://localhost:5174", "http://localhost:5173", ""):
        for path in (REFRESH, LOGOUT):
            reply = api.post(path, headers=with_cookie(session.refresh, Origin=origin))
            expect(reply, 403, "forbidden")
            assert refresh_cookie(reply) is None, f"{path} from {origin!r} changed the cookie"
    expect(api.get("/auth/me", session.access), 200)
    session = Session(expect(refresh(session.refresh, Origin=GOOD_ORIGIN), 200))
    expect(api.get(REFRESH, headers=with_cookie(session.refresh)), 405)
    expect(api.get(LOGOUT, headers=with_cookie(session.refresh)), 405)
    expect(api.post(LOGOUT, headers=with_cookie(session.refresh, Origin=GOOD_ORIGIN)), 204)


@case("Refresh tokens", "Tokens and codes appear only where the contract allows", HAS_REFRESH)
def token_bodies():
    """Looks for the refresh token in bodies and for tokens in error answers."""
    user = add_users(1)[0]
    challenge, code = start_login(user)
    signed_in = expect(answer(challenge, code), 200)
    session = Session(signed_in)
    refreshed = expect(refresh(session.refresh), 200)
    assert session.refresh.encode() not in signed_in.raw + refreshed.raw and refresh_cookie(refreshed).encode() not in refreshed.raw
    for reply in (answer(challenge, code), api.get("/auth/me", session.refresh), api.get("/users", session.access),
                  api.get(f"/nothing/{session.access}"), refresh(session.refresh + "x")):
        assert reply.status >= 400
        for value in (session.access, session.refresh, code, challenge):
            assert value.encode() not in reply.raw, f"{reply.status} repeats a secret"


# ---- Invites

INVITES = ["POST /invites", "POST /invites/preview", "POST /invites/accept"]
REFUSED = (400, 401, 404, 409, 410)


@case("Invites", "A link works once", INVITES)
def invite_reuse():
    """Accepts twice and previews afterwards."""
    token = invite()["token"]
    expect(api.post("/invites/accept", {"token": token, "password": PASSWORD}), 201)
    expect(api.post("/invites/accept", {"token": token, "password": "Another-pass-1"}), REFUSED)
    expect(api.post("/invites/preview", {"token": token}), REFUSED)


@case("Invites", "Ten accepts at the same moment create one user", INVITES)
def invite_race():
    """Accepts in parallel."""
    created = invite()
    statuses = [reply.status for reply in in_parallel(
        [lambda: api.post("/invites/accept", {"token": created["token"], "password": PASSWORD})] * 10, 10)]
    assert statuses.count(201) == 1 and set(statuses) <= {201, *REFUSED}, statuses
    assert scalar(f"SELECT count(*) FROM users WHERE email='{created['email']}'") == "1"


@case("Invites", "Tokens are long, random and stored only as a hash", INVITES)
def invite_token():
    """Checks length, difference and the stored value."""
    first, second = invite(), invite()
    assert len(first["token"]) >= 32 and first["token"][:12] != second["token"][:12]
    row = " ".join(sql(f"SELECT i::text FROM invites i WHERE id='{first['id']}'")[0])
    assert first["token"] not in row and first["token"].encode().hex() not in row


@case("Invites", "Guessed, expired and used links look the same", INVITES)
def invite_answers():
    """Compares the answers."""
    expired, used = invite(), invite()
    sql(f"UPDATE invites SET expires_at = now() - interval '1 second' WHERE id='{expired['id']}'")
    expect(api.post("/invites/accept", {"token": used["token"], "password": PASSWORD}), 201)
    for path, extra in (("/invites/preview", {}), ("/invites/accept", {"password": PASSWORD})):
        replies = [expect(api.post(path, {"token": token, **extra}), REFUSED)
                   for token in ("A" * len(used["token"]), expired["token"], used["token"])]
        same_answer(replies[0], replies[1], f"{path}: guessed and expired")
        same_answer(replies[0], replies[2], f"{path}: guessed and used")


@case("Invites", "Extra fields cannot raise the role or change the email", INVITES)
def invite_role():
    """Adds role, email and teams to the accept body."""
    created = invite()
    reply = api.post("/invites/accept", {"token": created["token"], "password": PASSWORD, "role": "admin",
                                         "email": "evil@test.local", "team_ids": [world.far_team]})
    if reply.status == 201:
        assert (reply.json["role"], reply.json["email"]) == ("staff", created["email"])
        assert scalar(f"SELECT count(*) FROM team_members WHERE user_id='{reply.json['id']}' AND team_id='{world.far_team}'") == "0"
    else:
        expect(reply, 400)


@case("Invites", "Passwords must have 10 to 128 characters, and a refusal keeps the link", INVITES)
def invite_password():
    """Tries bad lengths, then the shortest good one."""
    token = invite()["token"]
    for password in ("", "x" * 9, "x" * 129, "é" * 9, "x" * 60_000):
        expect(api.post("/invites/accept", {"token": token, "password": password}), 400, "validation_error")
    expect(api.post("/invites/accept", {"token": token, "password": "x" * 10}), 201)


@case("Invites", "An invite cannot take over an existing account", INVITES)
def invite_takeover():
    """Creates the account after the invite, then accepts."""
    created = invite()
    user = new_user()
    user["email"] = created["email"]
    sql(user_sql(user))
    expect(api.post("/invites/accept", {"token": created["token"], "password": "Another-pass-1"}), REFUSED)
    expect(api.login(user["email"]), 200)


@case("Invites", "Guessing many links does not hash passwords", INVITES, alone=True)
def invite_guess_cost():
    """Times wrong accept calls against a login."""
    guess = statistics.median(api.post("/invites/accept", {"token": uuid.uuid4().hex * 2, "password": PASSWORD}).ms for _ in range(15))
    login = statistics.median(api.login(f"{uuid.uuid4().hex}@test.local", "wrong").ms for _ in range(15))
    assert guess < login / 2, f"a wrong link costs {guess:.1f} ms, a login {login:.1f} ms"


# ---- Setup outside development

@case("Production settings", "Seed and email-log routes do not exist")
def dev_routes_hidden():
    """Calls the development routes anonymously and as admin."""
    for token in (None, admin["token"]):
        expect(production.api.post("/seed/users", token=token), 404, "not_found")
        expect(production.api.get("/dev/email-logs/latest", token=token), 404, "not_found")
    assert not [path for path in production.api.get("/api-docs/openapi.json").json["paths"] if path.startswith(("/dev", "/seed"))]


@case("Production settings", "The server refuses to start with sample or short secrets")
def unsafe_settings():
    """Starts the server with one unsafe value at a time."""
    for port, change in ((8096, {"JWT_SECRET": "short"}), (8099, {"JWT_SECRET": SAMPLE_KEY}), (8100, {"OTP_HMAC_SECRET": SAMPLE_KEY})):
        server = Server(port, **{"APP_ENV": "production", **change}).launch()
        try:
            assert server.process.wait(5) != 0
            assert next(iter(change)) in server.log(), server.log()
        except subprocess.TimeoutExpired:
            raise AssertionError(f"the server started with {change}")
        finally:
            server.stop()


@case("Production settings", "Login codes are not logged or stored in readable form")
def production_codes():
    """Signs in on the production server and searches its log."""
    user = add_users(1)[0]
    expect(production.api.login(user["email"]), 200)
    time.sleep(0.2)
    assert "login code for" not in production.log() and not re.search(r"code[^\n]{0,40}\b\d{6}\b", production.log())


@case("Browser access", "Only listed origins are allowed")
def cors_origins():
    """Sends good and bad origins."""
    for origin in ("http://localhost:3000", "http://localhost:5174"):
        reply = api.get("/health", headers={"Origin": origin})
        assert reply.headers.get("Access-Control-Allow-Origin") == origin
        if suite.has(*HAS_REFRESH):
            assert reply.headers.get("Access-Control-Allow-Credentials") == "true", "the browser cannot send the cookie"
    for origin in ("http://evil.example", "null", "http://localhost:3000.evil.example", "https://localhost:3000",
                   "http://localhost:5173", "http://LOCALHOST:3000.evil", "*"):
        for method, path in (("GET", "/health"), ("OPTIONS", "/health"), ("OPTIONS", REFRESH), ("POST", REFRESH)):
            reply = api.call(method, path, headers={"Origin": origin, "Access-Control-Request-Method": "POST"})
            assert reply.headers.get("Access-Control-Allow-Origin") is None, f"{origin} is allowed on {path}"


@case("Logs", "Logs hold no passwords, tokens, cookies, codes or secrets", alone=True)
def logs_clean():
    """Searches the server logs after every other case has run. The development code line is allowed."""
    secrets_used = {PASSWORD, JWT_SECRET, OTP_SECRET, DB_PASSWORD, "argon2", "taskapp_refresh", *seen_secrets, *harness.issued_tokens}
    for server in (main_server, production):
        log = "\n".join(line for line in server.log().splitlines() if "login code for" not in line)
        found = [value[:12] + "..." for value in secrets_used if value in log]
        assert not found, f"port {server.port}: {found}"
        assert "eyJ" not in log, f"port {server.port}: a token is in the log"
        leaked = harness.issued_codes & set(re.findall(r"(?<![\w.:-])\d{6}(?![\w.:-])", log))
        assert not leaked, f"port {server.port}: login codes {leaked} are in the log"
        assert "panicked" not in log, f"port {server.port}: a handler panicked"


@case("Logs", "No request caused an internal error", alone=True)
def logs_no_errors():
    """Looks for 500 answers in all server logs."""
    for server in (main_server, production):
        lines = [line for line in server.log().splitlines() if " ERROR " in line and "503" not in line]
        assert not lines, f"port {server.port}: {len(lines)} error lines, first: {lines[0][:400]}"


def main():
    """Starts a development and a production server, runs the cases and stops the servers."""
    global main_server, production, api, admin, alice, bob, world
    options = argparse.ArgumentParser()
    options.add_argument("--only")
    choice = options.parse_args()
    ensure_database()
    main_server = Server(8090).start()
    production = Server(8091, APP_ENV="production", RUST_LOG="debug,tower_http=debug,hyper=info,h2=info")
    try:
        api = main_server.api
        use_for_sign_in(api)
        production.start()
        expect(api.post("/seed/users"), 200)
        suite.load_routes(api)
        admin, alice, bob = add_users(1, "admin")[0], *add_users(2)
        world = World()
        return suite.run(workers=8, only=choice.only)
    finally:
        for server in (main_server, production):
            server.stop()


if __name__ == "__main__":
    sys.exit(main())
