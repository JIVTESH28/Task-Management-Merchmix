"""Checks every route in docs/API_CONTRACT.md: status codes, response shapes, errors and rules.

Usage: python3 security-tests/api_check.py [--only TEXT]
"""

import argparse
import datetime
import re
import sys
import uuid

from harness import (GENERAL_ID, PASSWORD, Server, Suite, Unavailable, add_users, ensure_database,
                     expect, refresh_cookie, scalar, sign_in, sql, task_sql, use_for_sign_in)

suite = Suite("API check")
TODAY = datetime.datetime.now(datetime.timezone.utc).date()
STATUSES = ("todo", "in_progress", "in_review", "done")
PRIORITIES = ("low", "medium", "high")
MOVE, DETAIL = "POST /tasks/{id}/move", "GET /tasks/{id}"


def is_uuid(value):
    """Reports whether the value is a UUID string."""
    return isinstance(value, str) and re.fullmatch(r"[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}", value) is not None


def is_text(value):
    """Reports whether the value is a string."""
    return isinstance(value, str)


def is_count(value):
    """Reports whether the value is a whole number of at least zero."""
    return type(value) is int and value >= 0


def is_number(value):
    """Reports whether the value is a number."""
    return type(value) in (int, float)


def is_bool(value):
    """Reports whether the value is true or false."""
    return type(value) is bool


def is_date(value):
    """Reports whether the value is a YYYY-MM-DD string."""
    return is_text(value) and re.fullmatch(r"\d{4}-\d\d-\d\d", value) is not None


def is_time(value):
    """Reports whether the value is an ISO timestamp with a zone."""
    return is_text(value) and re.match(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d.*(Z|[+-]\d\d:\d\d)$", value) is not None


def one_of(*options):
    """Returns a check for a fixed set of values."""
    return lambda value: value in options


def maybe(check):
    """Returns a check that also accepts null."""
    return lambda value: value is None or check(value)


def list_of(check):
    """Returns a check for a list whose items all pass."""
    return lambda value: isinstance(value, list) and all(matches(item, check) for item in value)


def matches(value, check):
    """Tests a value against a function or a shape, raising with the differences for a shape."""
    if isinstance(check, dict):
        shape(value, check)
        return True
    return check(value)


def shape(value, expected, extra=False):
    """Asserts that an object has exactly the expected fields with valid values. Returns the object."""
    assert isinstance(value, dict), f"expected an object, got {str(value)[:200]}"
    missing, unknown = set(expected) - set(value), set(value) - set(expected)
    assert not missing, f"missing fields {sorted(missing)}"
    assert extra or not unknown, f"fields not in the contract {sorted(unknown)}"
    for key, check in expected.items():
        assert matches(value[key], check), f"field {key} has a wrong value: {value[key]!r}"
    return value


USER = {"id": is_uuid, "full_name": is_text, "email": is_text, "role": one_of("admin", "staff")}
TEAM = {"id": is_uuid, "name": is_text, "member_count": is_count}
BOARD = {"id": is_uuid, "team_id": is_uuid, "team_name": is_text, "name": is_text}
TASK = {"id": is_uuid, "title": is_text, "description": is_text, "status": one_of(*STATUSES),
        "priority": one_of(*PRIORITIES), "assigned_to": maybe(is_text), "assigned_to_name": maybe(is_text),
        "board_id": is_uuid, "parent_id": maybe(is_uuid), "start_date": maybe(is_date), "due_date": maybe(is_date),
        "completed_at": maybe(is_time), "position": is_number, "subtask_count": is_count,
        "subtasks_done": is_count, "created_at": is_time, "updated_at": is_time}
TASK_REF = {"id": is_uuid, "title": is_text, "status": one_of(*STATUSES), "assigned_to_name": maybe(is_text),
            "due_date": maybe(is_date)}
LINK = {"id": is_uuid, "task": TASK_REF,
        "relation": one_of("blocks", "blocked_by", "relates_to", "duplicates", "duplicated_by")}
DETAILS = {"task": TASK, "parent": maybe(lambda v: matches(v, TASK_REF)), "subtasks": list_of(TASK_REF),
           "links": list_of(LINK)}
TOKEN = {"access_token": is_text, "token_type": one_of("Bearer"), "expires_in_seconds": is_count, "user": USER}
NOTE = {"id": is_uuid, "message": is_text, "task_id": is_uuid, "read": is_bool, "created_at": is_time}
MY_TASK = {"id": is_uuid, "title": is_text, "status": one_of(*STATUSES), "priority": one_of(*PRIORITIES),
           "assigned_to": is_text}
REPORT = {"total": is_count, "completed": is_count, "completion_percent": is_number, "overdue": is_count,
          "due_soon": is_count, "by_status": {key: is_count for key in STATUSES},
          "by_priority": {key: is_count for key in PRIORITIES},
          "by_assignee": list_of({"email": is_text, "full_name": is_text, "total": is_count,
                                  "completed": is_count, "overdue": is_count}),
          "daily": list_of({"date": is_date, "created": is_count, "completed": is_count})}

api = admin = None


def make_task(assignee=None, **fields):
    """Creates a task through the API, optionally assigns it, and returns it."""
    task = expect(api.post("/tasks", {"title": "Check task", **fields}, admin["token"]), 201).json
    if assignee:
        expect(api.post("/tasks/assign", {"task_ids": [task["id"]], "assignee_email": assignee["email"]},
                        admin["token"]), 200)
    return task


def make_board(*members):
    """Creates a team with the given members and one board. Returns (team, board)."""
    name = "Team " + uuid.uuid4().hex[:8]
    team = expect(api.post("/teams", {"name": name}, admin["token"]), 201).json
    if members:
        expect(api.post(f"/teams/{team['id']}/members", {"user_ids": [m["id"] for m in members]},
                        admin["token"]), 200)
    return team, expect(api.post("/boards", {"team_id": team["id"], "name": "Main"}, admin["token"]), 201).json


def staff_user(**options):
    """Returns one new staff user in the General team."""
    return add_users(1, **options)[0]


def planning():
    """Stops the case with 'not available' while planning features are missing."""
    if not suite.has("POST /boards"):
        raise Unavailable("planning features")


# ---- Platform

@suite.case("GET /health returns status, database and redis", group="Platform")
def health():
    """Checks the health body."""
    shape(expect(api.get("/health"), 200).json, {"status": one_of("ok"), "database": one_of("up"), "redis": one_of("up")})


@suite.case("GET /docs serves Swagger UI", group="Platform")
def docs():
    """Checks that the documentation page opens."""
    reply = api.get("/docs/")
    assert reply.status == 200 and b"swagger" in reply.raw.lower(), reply


@suite.case("Unknown route gives 404 in the error shape", group="Platform")
def unknown_route():
    """Checks the fallback."""
    expect(api.get("/nothing-here"), 404, "not_found")


@suite.case("Wrong method keeps the error shape", group="Platform")
def wrong_method():
    """Checks 405, which the contract does not list."""
    expect(api.delete("/health"), 405)


@suite.case("Malformed JSON gives 400", group="Platform")
def malformed_json():
    """Checks several unreadable bodies."""
    for raw in (b"{", b"", b"[]", b"null", b'{"email": 1, "password": 2}', b"\xff\xfe"):
        expect(api.call("POST", "/auth/login", raw=raw), 400, "validation_error")


@suite.case("Missing content type gives 400", group="Platform")
def content_type():
    """Checks a JSON body labelled as text."""
    expect(api.call("POST", "/auth/login", raw=b"{}", headers={"Content-Type": "text/plain"}), 400, "validation_error")


@suite.case("Body over 64 KB gives 413", group="Platform")
def big_body():
    """Checks the body limit."""
    expect(api.post("/auth/login", {"email": "a@b.c", "password": "x" * 70_000}), 413, "payload_too_large")


@suite.case("Every contract route is in the OpenAPI document", group="Platform")
def openapi_complete():
    """Compares the contract tables with the served document."""
    from harness import ROOT
    text = (ROOT / "docs/API_CONTRACT.md").read_text()
    routes = re.findall(r"^\| `(GET|POST|PATCH|DELETE) ([^`?]+)[^`]*`", text, re.M)
    missing = [f"{method} {path}" for method, path in routes if not suite.has(f"{method} {path}")]
    assert routes, "no routes found in the contract"
    if missing:
        raise Unavailable(", ".join(missing))


# ---- Accounts

@suite.case("POST /seed/users returns two users and is safe to repeat", group="Accounts")
def seed():
    """Seeds twice and compares."""
    first, second = (expect(api.post("/seed/users"), 200).json for _ in range(2))
    shape(first, {"users": list_of(USER)})
    assert first == second and len(first["users"]) == 2, "seeding twice changed the users"
    assert {u["email"]: u["role"] for u in first["users"]} == {
        "admin@example.com": "admin", "jamesbond@example.com": "staff"}


@suite.case("POST /auth/login returns a challenge, then POST /auth/verify-2fa a token", group="Accounts")
def login_steps():
    """Signs in with both steps and uses the token."""
    user = staff_user()
    challenge = shape(expect(api.login(user["email"]), 200).json,
                      {"login_challenge_id": is_uuid, "expires_in_seconds": is_count, "message": is_text})
    assert challenge["expires_in_seconds"] == 300
    mail = shape(expect(api.get(f"/dev/email-logs/latest?email={user['email']}"), 200).json,
                 {"to": one_of(user["email"]), "subject": is_text, "code": lambda v: re.fullmatch(r"\d{6}", v) is not None,
                  "login_challenge_id": one_of(challenge["login_challenge_id"]), "created_at": is_time})
    body = shape(expect(api.post("/auth/verify-2fa", {"login_challenge_id": challenge["login_challenge_id"], "code": mail["code"]}), 200).json, TOKEN)
    assert body["expires_in_seconds"] == 900, f"access token lasts {body['expires_in_seconds']} seconds"
    assert expect(api.get("/auth/me", body["access_token"]), 200).json == body["user"]


@suite.case("POST /auth/refresh returns the same body and a new cookie", group="Accounts", needs=["POST /auth/refresh"])
def refresh():
    """Refreshes once, and once without a cookie."""
    session = sign_in(staff_user())
    reply = expect(api.post("/auth/refresh", headers={"Cookie": f"taskapp_refresh={session.refresh}"}), 200)
    shape(reply.json, TOKEN)
    assert refresh_cookie(reply) not in (None, "", session.refresh)
    expect(api.get("/auth/me", reply.json["access_token"]), 200)
    expect(api.post("/auth/refresh"), 401, "unauthorized")


@suite.case("POST /auth/logout gives 204 with and without a cookie", group="Accounts", needs=["POST /auth/logout"])
def logout():
    """Signs out twice."""
    session = sign_in(staff_user())
    for headers in ({"Cookie": f"taskapp_refresh={session.refresh}"}, {}):
        assert expect(api.post("/auth/logout", headers=headers), 204).raw == b""
    expect(api.get("/auth/me", session.access), 401, "unauthorized")


@suite.case("Login ignores email case and outer spaces", group="Accounts")
def login_case():
    """Signs in with a differently written email."""
    expect(api.login("  " + staff_user()["email"].upper() + " "), 200)


@suite.case("Unknown email and wrong password give the same 401", group="Accounts")
def login_wrong():
    """Compares both failures."""
    wrong = expect(api.login(staff_user()["email"], "wrong"), 401, "invalid_credentials")
    unknown = expect(api.login(f"{uuid.uuid4().hex}@test.local", "wrong"), 401, "invalid_credentials")
    assert wrong.json == unknown.json


@suite.case("Login validates its fields", group="Accounts")
def login_validation():
    """Tries missing and malformed fields."""
    for body in ({}, {"email": "a@b.c"}, {"password": "x"}, {"email": "nope", "password": "x"},
                 {"email": "a@b.c", "password": ""}, {"email": None, "password": None}):
        expect(api.post("/auth/login", body), 400, "validation_error")


@suite.case("GET /auth/me returns the user", group="Accounts")
def me():
    """Checks the profile and its 401."""
    user = staff_user()
    assert shape(expect(api.get("/auth/me", user["token"]), 200).json, USER)["id"] == user["id"]
    expect(api.get("/auth/me"), 401, "unauthorized")


@suite.case("POST /auth/verify-2fa validates its fields", group="Accounts")
def verify_validation():
    """Tries malformed codes and an unknown challenge."""
    for body in ({}, {"login_challenge_id": "x", "code": "123456"},
                 {"login_challenge_id": str(uuid.uuid4()), "code": "12"}):
        expect(api.post("/auth/verify-2fa", body), 400, "validation_error")
    expect(api.post("/auth/verify-2fa", {"login_challenge_id": str(uuid.uuid4()), "code": "123456"}), 401, "invalid_code")


@suite.case("GET /dev/email-logs/latest gives 404 for an address with no mail", group="Accounts")
def email_log_none():
    """Checks the empty case."""
    expect(api.get(f"/dev/email-logs/latest?email={uuid.uuid4().hex}@test.local"), 404, "not_found")


@suite.case("GET /users lists users", group="Accounts")
def users():
    """Checks the admin list."""
    user = staff_user()
    body = shape(expect(api.get("/users", admin["token"]), 200).json, {"users": list_of(USER)})
    assert user["id"] in {row["id"] for row in body["users"]}


# ---- Tasks

@suite.case("POST /tasks returns the full Task", group="Tasks")
def create_task():
    """Creates a task with only a title and checks the defaults."""
    planning()
    task = shape(make_task(title="  Plan  "), TASK)
    assert (task["title"], task["description"], task["status"], task["priority"]) == ("Plan", "", "todo", "medium")
    assert task["board_id"] == GENERAL_ID and task["assigned_to"] is None and task["completed_at"] is None


@suite.case("POST /tasks validates title, description, enums and dates", group="Tasks")
def create_task_validation():
    """Tries bad values for each field."""
    bad = [{}, {"title": ""}, {"title": "  "}, {"title": "x" * 201}, {"title": "a", "description": "x" * 5001},
           {"title": "a", "status": "nope"}, {"title": "a", "priority": "urgent"}, {"title": 5}]
    if suite.has("POST /boards"):
        bad += [{"title": "a", "due_date": "2026-13-01"}, {"title": "a", "start_date": "2026-05-02", "due_date": "2026-05-01"},
                {"title": "a", "board_id": "x"}]
    for body in bad:
        expect(api.post("/tasks", body, admin["token"]), 400, "validation_error")


@suite.case("POST /tasks accepts the longest title and description", group="Tasks")
def create_task_limits():
    """Creates a task at the limits, counting characters."""
    task = make_task(title="é" * 200, description="é" * 5000)
    assert len(task["title"]) == 200 and len(task["description"]) == 5000


@suite.case("POST /tasks with an unknown board or parent is refused", group="Tasks", needs=["POST /boards"])
def create_task_unknown_refs():
    """Uses IDs that do not exist."""
    for field in ("board_id", "parent_id"):
        expect(api.post("/tasks", {"title": "a", field: str(uuid.uuid4())}, admin["token"]), (400, 404))


@suite.case("GET /tasks pages with limit, offset and total", group="Tasks")
def list_tasks():
    """Checks paging, order and limits."""
    for _ in range(3):
        make_task()
    body = expect(api.get("/tasks?limit=2&offset=1", admin["token"]), 200).json
    assert set(body) == {"tasks", "total"} and len(body["tasks"]) == 2 and body["total"] >= 3
    if suite.has("POST /boards"):
        shape(body, {"tasks": list_of(TASK), "total": is_count})
    for query in ("limit=0", "limit=101", "limit=x", "offset=-1", "limit=99999999999999999999"):
        expect(api.get(f"/tasks?{query}", admin["token"]), 400, "validation_error")


@suite.case("POST /tasks/assign assigns and counts", group="Tasks")
def assign():
    """Assigns two tasks, with one ID repeated."""
    user, first, second = staff_user(), make_task(), make_task()
    body = expect(api.post("/tasks/assign", {"task_ids": [first["id"], second["id"], first["id"]],
                                             "assignee_email": user["email"]}, admin["token"]), 200).json
    assert set(body) == {"tasks", "assigned_count"} and body["assigned_count"] == 2
    assert {task["assigned_to"] for task in body["tasks"]} == {user["email"]}


@suite.case("Assignment is all or nothing", group="Tasks")
def assign_atomic():
    """Mixes a real and an unknown task ID."""
    user, task = staff_user(), make_task()
    expect(api.post("/tasks/assign", {"task_ids": [task["id"], str(uuid.uuid4())],
                                      "assignee_email": user["email"]}, admin["token"]), 404, "not_found")
    assert scalar(f"SELECT assigned_to_id IS NULL FROM tasks WHERE id='{task['id']}'") == "t"


@suite.case("Assignment validates its input", group="Tasks")
def assign_validation():
    """Tries an empty list, bad IDs and an unknown person."""
    task = make_task()["id"]
    for body in ({"task_ids": [], "assignee_email": "a@b.c"}, {"task_ids": ["x"], "assignee_email": "a@b.c"},
                 {"task_ids": [task], "assignee_email": "nope"}, {"task_ids": [task]}):
        expect(api.post("/tasks/assign", body, admin["token"]), 400, "validation_error")
    expect(api.post("/tasks/assign", {"task_ids": [task], "assignee_email": "ghost@test.local"}, admin["token"]), (400, 404))


@suite.case("Assigning to a person outside the board's team gives 400", group="Tasks", needs=["POST /boards"])
def assign_outsider():
    """Assigns a task on a new team's board to a non-member."""
    _, board = make_board()
    task = make_task(board_id=board["id"])
    expect(api.post("/tasks/assign", {"task_ids": [task["id"]], "assignee_email": staff_user()["email"]},
                    admin["token"]), 400, "validation_error")


@suite.case("PATCH /tasks/{id} edits every field", group="Tasks", needs=["POST /boards"])
def patch_task():
    """Changes all fields, then clears dates and parent with null."""
    parent, task = make_task(), make_task()
    changes = {"title": "New", "description": "Text", "status": "in_review", "priority": "low",
               "start_date": "2027-01-01", "due_date": "2027-01-02", "parent_id": parent["id"]}
    body = shape(expect(api.patch(f"/tasks/{task['id']}", changes, admin["token"]), 200).json, TASK)
    assert {key: body[key] for key in changes} == changes
    cleared = {"start_date": None, "due_date": None, "parent_id": None}
    body = expect(api.patch(f"/tasks/{task['id']}", cleared, admin["token"]), 200).json
    assert {key: body[key] for key in cleared} == cleared and body["title"] == "New"


@suite.case("PATCH /tasks/{id} validates its input", group="Tasks")
def patch_validation():
    """Tries bad values and a bad and unknown ID."""
    task = make_task()["id"]
    for body in ({}, {"title": ""}, {"status": "x"}, {"unknown": 1}):
        expect(api.patch(f"/tasks/{task}", body, admin["token"]), 400, "validation_error")
    expect(api.patch("/tasks/not-a-uuid", {"title": "a"}, admin["token"]), 400, "validation_error")
    expect(api.patch(f"/tasks/{uuid.uuid4()}", {"title": "a"}, admin["token"]), 404, "not_found")


@suite.case("Changing one date is checked against the stored other date", group="Tasks", needs=["POST /boards"])
def patch_dates():
    """Moves the due date before the stored start date."""
    task = make_task(start_date="2027-02-10", due_date="2027-02-20")["id"]
    expect(api.patch(f"/tasks/{task}", {"due_date": "2027-02-01"}, admin["token"]), 400, "validation_error")


@suite.case("Staff can change the status of their own task", group="Tasks")
def staff_status():
    """Edits status as the assignee, then tries the title."""
    user = staff_user()
    task = make_task(user)["id"]
    assert expect(api.patch(f"/tasks/{task}", {"status": "in_progress"}, user["token"]), 200).json["status"] == "in_progress"
    expect(api.patch(f"/tasks/{task}", {"title": "Mine"}, user["token"]), 403, "forbidden")


@suite.case("completed_at is set on done and cleared after", group="Tasks", needs=["POST /boards"])
def completed_at():
    """Moves a task in and out of done through PATCH and move."""
    task = make_task()["id"]
    assert expect(api.patch(f"/tasks/{task}", {"status": "done"}, admin["token"]), 200).json["completed_at"]
    assert expect(api.patch(f"/tasks/{task}", {"status": "todo"}, admin["token"]), 200).json["completed_at"] is None
    if suite.has(MOVE):
        assert expect(api.post(f"/tasks/{task}/move", {"status": "done"}, admin["token"]), 200).json["completed_at"]
        assert expect(api.post(f"/tasks/{task}/move", {"status": "in_review"}, admin["token"]), 200).json["completed_at"] is None


@suite.case("GET /tasks/view-my-tasks has the documented shape", group="Tasks")
def my_tasks():
    """Checks the list for a user with two of three tasks."""
    user = staff_user()
    mine = {make_task(user)["id"], make_task(user)["id"]}
    make_task()
    body = shape(expect(api.get("/tasks/view-my-tasks", user["token"]), 200).json,
                 {"user": {"email": is_text, "role": is_text}, "tasks": lambda v: isinstance(v, list),
                  "summary": {"total_assigned_tasks": is_count}, "cache": {"hit": is_bool}})
    for row in body["tasks"]:
        shape(row, MY_TASK, extra=True)
    assert {row["id"] for row in body["tasks"]} == mine and body["summary"]["total_assigned_tasks"] == 2


# ---- Cache and notifications

def cache_state(user):
    """Reads the user's list and returns (hit, tasks by ID)."""
    body = expect(api.get("/tasks/view-my-tasks", user["token"]), 200).json
    return body["cache"]["hit"], {row["id"]: row for row in body["tasks"]}


def warm(user):
    """Reads the list twice so that it is cached."""
    cache_state(user)
    assert cache_state(user)[0], "second read did not come from the cache"


@suite.case("First read is a miss and the second a hit", group="Cache and notifications")
def cache_hit():
    """Reads twice."""
    user = staff_user()
    make_task(user)
    assert not cache_state(user)[0], "first read was a hit"
    assert cache_state(user)[0], "second read was a miss"


@suite.case("Editing and reassigning clear the cache of both people", group="Cache and notifications")
def cache_clear():
    """Edits a task, then gives it to someone else."""
    old, new = add_users(2)
    task = make_task(old)["id"]
    warm(old), warm(new)
    expect(api.patch(f"/tasks/{task}", {"title": "Changed"}, admin["token"]), 200)
    hit, tasks = cache_state(old)
    assert not hit and tasks[task]["title"] == "Changed"
    warm(old)
    expect(api.post("/tasks/assign", {"task_ids": [task], "assignee_email": new["email"]}, admin["token"]), 200)
    assert cache_state(old) == (False, {}), "old assignee still sees the task"
    hit, tasks = cache_state(new)
    assert not hit and task in tasks


@suite.case("Moving a task clears the cache", group="Cache and notifications", needs=[MOVE])
def cache_move():
    """Moves a task and reads the list."""
    user = staff_user()
    task = make_task(user)["id"]
    warm(user)
    expect(api.post(f"/tasks/{task}/move", {"status": "done"}, user["token"]), 200)
    hit, tasks = cache_state(user)
    assert not hit and tasks[task]["status"] == "done"


@suite.case("Deleting a parent clears the cache of the subtask's assignee", group="Cache and notifications",
            needs=["DELETE /tasks/{id}", "POST /boards"])
def cache_delete():
    """Deletes a parent whose subtask belongs to the user."""
    user, parent = staff_user(), make_task()
    make_task(user, parent_id=parent["id"])
    warm(user)
    expect(api.delete(f"/tasks/{parent['id']}", admin["token"]), 204)
    assert cache_state(user) == (False, {})


@suite.case("GET /notifications after an assignment, then POST /notifications/read", group="Cache and notifications")
def notifications():
    """Counts unread messages before and after marking them."""
    user = staff_user()
    task = make_task(user, title="Read me")["id"]
    body = shape(expect(api.get("/notifications", user["token"]), 200).json,
                 {"notifications": list_of(NOTE), "unread_count": is_count})
    assert body["unread_count"] == 1 and body["notifications"][0]["task_id"] == task
    reply = expect(api.post("/notifications/read", token=user["token"]), 204)
    assert reply.raw == b""
    body = expect(api.get("/notifications", user["token"]), 200).json
    assert body["unread_count"] == 0 and body["notifications"][0]["read"] is True


@suite.case("Assigning again to the same person sends no second message", group="Cache and notifications")
def notifications_repeat():
    """Assigns the same task twice."""
    user = staff_user()
    task = make_task(user)["id"]
    expect(api.post("/tasks/assign", {"task_ids": [task], "assignee_email": user["email"]}, admin["token"]), 200)
    assert expect(api.get("/notifications", user["token"]), 200).json["unread_count"] == 1


@suite.case("GET /notifications returns the newest 20", group="Cache and notifications")
def notifications_limit():
    """Assigns 25 tasks."""
    user = staff_user()
    pairs = [task_sql(admin["id"]) for _ in range(25)]
    sql("".join(statement for _, statement in pairs))
    expect(api.post("/tasks/assign", {"task_ids": [identity for identity, _ in pairs],
                                      "assignee_email": user["email"]}, admin["token"]), 200)
    body = expect(api.get("/notifications", user["token"]), 200).json
    assert len(body["notifications"]) == 20 and body["unread_count"] == 25


# ---- Teams and boards

@suite.case("POST /teams, and the creator becomes a member", group="Teams and boards", needs=["POST /teams"])
def create_team():
    """Creates a team, repeats the name and tries bad names."""
    name = "Team " + uuid.uuid4().hex[:8]
    team = shape(expect(api.post("/teams", {"name": name}, admin["token"]), 201).json, TEAM)
    assert team["member_count"] == 1
    expect(api.post("/teams", {"name": name}, admin["token"]), 409, "conflict")
    for bad in ({}, {"name": " "}, {"name": "x" * 101}):
        expect(api.post("/teams", bad, admin["token"]), 400, "validation_error")


@suite.case("GET /teams lists teams, for staff only their own", group="Teams and boards", needs=["GET /teams", "POST /teams"])
def list_teams():
    """Compares the admin and staff lists."""
    user = staff_user()
    mine, other = make_board(user)[0]["id"], make_board()[0]["id"]
    everything = shape(expect(api.get("/teams", admin["token"]), 200).json, {"teams": list_of(TEAM)})
    assert {mine, other} <= {team["id"] for team in everything["teams"]}
    own = {team["id"] for team in expect(api.get("/teams", user["token"]), 200).json["teams"]}
    assert own == {mine, GENERAL_ID}, own


@suite.case("Team members: list, add twice, remove", group="Teams and boards",
            needs=["GET /teams/{id}/members", "POST /teams/{id}/members", "DELETE /teams/{id}/members/{user_id}"])
def team_members():
    """Walks through the member routes."""
    user, (team, _) = staff_user(), make_board()
    path = f"/teams/{team['id']}/members"
    for _ in range(2):
        body = shape(expect(api.post(path, {"user_ids": [user["id"]]}, admin["token"]), 200).json, {"members": list_of(USER)})
        assert len(body["members"]) == 2
    assert len(expect(api.get(path, user["token"]), 200).json["members"]) == 2
    expect(api.delete(f"{path}/{user['id']}", admin["token"]), 204)
    assert len(expect(api.get(path, admin["token"]), 200).json["members"]) == 1
    expect(api.post(path, {"user_ids": [str(uuid.uuid4())]}, admin["token"]), (400, 404))
    expect(api.get(f"/teams/{uuid.uuid4()}/members", admin["token"]), 404, "not_found")


@suite.case("Removing a member with open tasks gives 409", group="Teams and boards",
            needs=["DELETE /teams/{id}/members/{user_id}", "POST /boards"])
def remove_busy_member():
    """Removes a member before and after their task is done."""
    user = staff_user()
    team, board = make_board(user)
    task = make_task(user, board_id=board["id"])["id"]
    path = f"/teams/{team['id']}/members/{user['id']}"
    expect(api.delete(path, admin["token"]), 409, "conflict")
    expect(api.patch(f"/tasks/{task}", {"status": "done"}, admin["token"]), 200)
    expect(api.delete(path, admin["token"]), 204)


@suite.case("POST /boards and GET /boards", group="Teams and boards", needs=["POST /boards", "GET /boards"])
def boards():
    """Creates a board, repeats it, and lists by team."""
    team, board = make_board()
    shape(board, BOARD)
    body = {"team_id": team["id"], "name": "Main"}
    expect(api.post("/boards", body, admin["token"]), 409, "conflict")
    expect(api.post("/boards", {**body, "name": ""}, admin["token"]), 400, "validation_error")
    expect(api.post("/boards", {**body, "team_id": str(uuid.uuid4())}, admin["token"]), (400, 404))
    found = shape(expect(api.get(f"/boards?team_id={team['id']}", admin["token"]), 200).json, {"boards": list_of(BOARD)})
    assert found["boards"] == [board]
    expect(api.get("/boards?team_id=x", admin["token"]), 400, "validation_error")


@suite.case("GET /boards/{id}/tasks: shape, filters and order", group="Teams and boards",
            needs=["GET /boards/{id}/tasks", "POST /boards"])
def board_tasks():
    """Checks a small board with filters."""
    user = staff_user()
    _, board = make_board(user)
    first = make_task(board_id=board["id"], status="done", priority="high")["id"]
    second = make_task(user, board_id=board["id"])["id"]
    path = f"/boards/{board['id']}/tasks"
    body = shape(expect(api.get(path, admin["token"]), 200).json, {"board": BOARD, "tasks": list_of(TASK), "truncated": is_bool})
    assert [task["id"] for task in body["tasks"]] == [second, first] and body["truncated"] is False

    def ids(query):
        """Returns the task IDs for a filter."""
        return [task["id"] for task in expect(api.get(path + query, admin["token"]), 200).json["tasks"]]
    assert ids("?priority=high") == [first] and ids(f"?assignee_email={user['email']}") == [second]
    expect(api.get(path + "?priority=x", admin["token"]), 400, "validation_error")
    expect(api.get(f"/boards/{uuid.uuid4()}/tasks", admin["token"]), 404, "not_found")


@suite.case("A board returns at most 500 tasks and says so", group="Teams and boards",
            needs=["GET /boards/{id}/tasks", "POST /boards"])
def board_truncated():
    """Fills a board with 501 tasks."""
    _, board = make_board()
    sql(f"INSERT INTO tasks (title, created_by_id, board_id) SELECT 'Row '||n, '{admin['id']}', '{board['id']}' FROM generate_series(1,501) n")
    body = expect(api.get(f"/boards/{board['id']}/tasks", admin["token"]), 200).json
    assert len(body["tasks"]) == 500 and body["truncated"] is True


# ---- Planning

@suite.case("GET /tasks/{id} returns task, parent, subtasks and links", group="Planning", needs=[DETAIL, "POST /tasks/{id}/links"])
def task_details():
    """Builds a small family of tasks and reads both sides."""
    parent, other = make_task(), make_task()
    child = make_task(parent_id=parent["id"], status="done")
    expect(api.post(f"/tasks/{parent['id']}/links", {"target_id": other["id"], "kind": "blocks"}, admin["token"]), 201)
    body = shape(expect(api.get(f"/tasks/{parent['id']}", admin["token"]), 200).json, DETAILS)
    assert body["parent"] is None and [row["id"] for row in body["subtasks"]] == [child["id"]]
    assert (body["task"]["subtask_count"], body["task"]["subtasks_done"]) == (1, 1)
    assert [(row["relation"], row["task"]["id"]) for row in body["links"]] == [("blocks", other["id"])]
    body = shape(expect(api.get(f"/tasks/{child['id']}", admin["token"]), 200).json, DETAILS)
    assert body["parent"]["id"] == parent["id"]
    expect(api.get(f"/tasks/{uuid.uuid4()}", admin["token"]), 404, "not_found")


@suite.case("Links show the right relation from both sides", group="Planning",
            needs=[DETAIL, "POST /tasks/{id}/links", "DELETE /tasks/{id}/links/{link_id}"])
def links():
    """Checks each kind, conflicts, bad input and removal."""
    pairs = {"blocks": "blocked_by", "relates_to": "relates_to", "duplicates": "duplicated_by"}
    for kind, reverse in pairs.items():
        source, target = make_task()["id"], make_task()["id"]
        path = f"/tasks/{source}/links"
        link = shape(expect(api.post(path, {"target_id": target, "kind": kind}, admin["token"]), 201).json, LINK)
        assert link["relation"] == kind and link["task"]["id"] == target
        seen = expect(api.get(f"/tasks/{target}", admin["token"]), 200).json["links"]
        assert [(row["relation"], row["task"]["id"]) for row in seen] == [(reverse, source)]
        expect(api.post(path, {"target_id": target, "kind": kind}, admin["token"]), 409, "conflict")
        expect(api.post(path, {"target_id": source, "kind": kind}, admin["token"]), 400, "validation_error")
        expect(api.post(path, {"target_id": str(uuid.uuid4()), "kind": kind}, admin["token"]), (400, 404))
        expect(api.delete(f"/tasks/{make_task()['id']}/links/{link['id']}", admin["token"]), 404, "not_found")
        expect(api.delete(f"{path}/{link['id']}", admin["token"]), 204)
        expect(api.delete(f"{path}/{link['id']}", admin["token"]), 404, "not_found")


@suite.case("A relates_to link cannot be added again from the other side", group="Planning", needs=["POST /tasks/{id}/links"])
def links_mirror():
    """Adds the mirror of an existing symmetric link."""
    first, second = make_task()["id"], make_task()["id"]
    expect(api.post(f"/tasks/{first}/links", {"target_id": second, "kind": "relates_to"}, admin["token"]), 201)
    expect(api.post(f"/tasks/{second}/links", {"target_id": first, "kind": "relates_to"}, admin["token"]), 409, "conflict")


@suite.case("Subtasks go one level deep and stay on the parent's board", group="Planning", needs=["POST /boards"])
def subtasks():
    """Tries a grandchild, a parent with children as a child, itself, and another board."""
    _, board = make_board()
    parent = make_task(board_id=board["id"])
    child = make_task(parent_id=parent["id"])
    assert child["board_id"] == board["id"], "subtask is not on the parent's board"
    expect(api.post("/tasks", {"title": "x", "parent_id": child["id"]}, admin["token"]), 400, "validation_error")
    expect(api.post("/tasks", {"title": "x", "parent_id": parent["id"], "board_id": GENERAL_ID}, admin["token"]), 400, "validation_error")
    for target in (make_task(board_id=board["id"])["id"], parent["id"], make_task()["id"]):
        expect(api.patch(f"/tasks/{parent['id']}", {"parent_id": target}, admin["token"]), 400, "validation_error")


@suite.case("DELETE /tasks/{id} also deletes subtasks", group="Planning", needs=["DELETE /tasks/{id}", DETAIL, "POST /boards"])
def delete_task():
    """Deletes a parent and looks for the child."""
    parent = make_task()
    child = make_task(parent_id=parent["id"])
    assert expect(api.delete(f"/tasks/{parent['id']}", admin["token"]), 204).raw == b""
    for identity in (parent["id"], child["id"]):
        expect(api.get(f"/tasks/{identity}", admin["token"]), 404, "not_found")
    expect(api.delete(f"/tasks/{parent['id']}", admin["token"]), 404, "not_found")


@suite.case("POST /tasks/{id}/move places tasks exactly", group="Planning", needs=[MOVE, "GET /boards/{id}/tasks", "POST /boards"])
def move():
    """Moves to the end, between, to the top, and to an empty column."""
    _, board = make_board()
    a, b, c, d = (make_task(board_id=board["id"])["id"] for _ in range(4))

    def column(status="todo"):
        """Returns the IDs in a column, in order."""
        rows = expect(api.get(f"/boards/{board['id']}/tasks", admin["token"]), 200).json["tasks"]
        return [row["id"] for row in rows if row["status"] == status]

    def go(task, **body):
        """Moves one task."""
        return shape(expect(api.post(f"/tasks/{task}/move", body, admin["token"]), 200).json, TASK)
    go(a, status="todo")
    assert column() == [b, c, d, a], "no neighbours did not mean the end"
    go(a, status="todo", after_id=b, before_id=c)
    assert column() == [b, a, c, d], "not placed between"
    go(d, status="todo", before_id=b)
    assert column() == [d, b, a, c], "not placed at the top"
    go(b, status="in_review")
    assert column("in_review") == [b] and column() == [d, a, c]


@suite.case("Sixty moves into the same gap keep the order", group="Planning", needs=[MOVE, "GET /boards/{id}/tasks", "POST /boards"])
def move_small_gap():
    """Halves the same gap until positions must be spread out again."""
    _, board = make_board()
    top, x, y = (make_task(board_id=board["id"])["id"] for _ in range(3))
    for _ in range(30):
        for task, below in ((y, x), (x, y)):
            expect(api.post(f"/tasks/{task}/move", {"status": "todo", "after_id": top, "before_id": below}, admin["token"]), 200)
    rows = expect(api.get(f"/boards/{board['id']}/tasks", admin["token"]), 200).json["tasks"]
    assert [row["id"] for row in rows] == [top, x, y]
    assert len({row["position"] for row in rows}) == 3, "two tasks share a position"


@suite.case("Move validates status and neighbours", group="Planning", needs=[MOVE, "POST /boards"])
def move_validation():
    """Uses a bad status, itself, and neighbours from another board or column."""
    _, board = make_board()
    task, elsewhere, done = make_task(board_id=board["id"])["id"], make_task()["id"], make_task(board_id=board["id"], status="done")["id"]
    path = f"/tasks/{task}/move"
    expect(api.post(path, {}, admin["token"]), 400, "validation_error")
    expect(api.post(path, {"status": "x"}, admin["token"]), 400, "validation_error")
    for neighbour in (task, elsewhere, done, str(uuid.uuid4())):
        expect(api.post(path, {"status": "todo", "after_id": neighbour}, admin["token"]), (400, 404, 409))
    expect(api.post(f"/tasks/{uuid.uuid4()}/move", {"status": "todo"}, admin["token"]), 404, "not_found")


# ---- Invites

def make_invite(**changes):
    """Creates an invite and returns (request, response)."""
    body = {"email": f"i{uuid.uuid4().hex[:12]}@test.local", "full_name": "New Person", "role": "staff",
            "team_ids": [GENERAL_ID], **changes}
    return body, expect(api.post("/invites", body, admin["token"]), 201).json


@suite.case("Invite from creation to sign-in", group="Invites",
            needs=["POST /invites", "GET /invites", "POST /invites/preview", "POST /invites/accept"])
def invite_flow():
    """Creates, lists, previews and accepts an invite, then signs in."""
    body, invite = make_invite()
    shape(invite, {"id": is_uuid, "email": is_text, "token": is_text, "expires_at": is_time})
    expires = datetime.datetime.fromisoformat(invite["expires_at"][:19]).date()
    assert (expires - TODAY).days in (6, 7, 8), f"expires on {expires}"
    pending = shape(expect(api.get("/invites", admin["token"]), 200).json,
                    {"invites": list_of({"id": is_uuid, "email": is_text, "full_name": is_text, "role": is_text, "expires_at": is_time})})
    assert invite["id"] in {row["id"] for row in pending["invites"]}
    seen = expect(api.post("/invites/preview", {"token": invite["token"]}), 200).json
    assert seen == {"email": body["email"], "full_name": body["full_name"]}
    user = shape(expect(api.post("/invites/accept", {"token": invite["token"], "password": PASSWORD}), 201).json, USER)
    assert (user["email"], user["role"]) == (body["email"], "staff")
    expect(api.login(body["email"]), 200)
    pending = expect(api.get("/invites", admin["token"]), 200).json["invites"]
    assert invite["id"] not in {row["id"] for row in pending}, "accepted invite is still pending"
    assert scalar(f"SELECT count(*) FROM team_members WHERE user_id='{user['id']}'") == "1"


@suite.case("Invite validation and conflicts", group="Invites", needs=["POST /invites"])
def invite_validation():
    """Tries bad fields, an existing user and a second pending invite."""
    body, _ = make_invite()
    expect(api.post("/invites", body, admin["token"]), 409, "conflict")
    expect(api.post("/invites", {**body, "email": "admin@example.com"}, admin["token"]), 409, "conflict")
    for change in ({"email": "x"}, {"full_name": ""}, {"role": "root"}, {"team_ids": ["x"]}):
        expect(api.post("/invites", {**body, "email": "fresh-" + body["email"], **change}, admin["token"]), 400, "validation_error")
    expect(api.post("/invites", {**body, "email": "fresh-" + body["email"], "team_ids": [str(uuid.uuid4())]}, admin["token"]), (400, 404))


@suite.case("DELETE /invites/{id} cancels the invite", group="Invites", needs=["DELETE /invites/{id}", "POST /invites", "POST /invites/accept"])
def invite_delete():
    """Cancels an invite and tries its token."""
    _, invite = make_invite()
    expect(api.delete(f"/invites/{invite['id']}", admin["token"]), 204)
    expect(api.post("/invites/accept", {"token": invite["token"], "password": PASSWORD}), (400, 401, 404, 410))
    expect(api.delete(f"/invites/{invite['id']}", admin["token"]), 404, "not_found")


@suite.case("An expired invite can be replaced by a new one", group="Invites", needs=["POST /invites"])
def invite_renew():
    """Expires an invite and invites the same email again."""
    body, invite = make_invite()
    sql(f"UPDATE invites SET expires_at = now() - interval '1 minute' WHERE id='{invite['id']}'")
    expect(api.post("/invites", body, admin["token"]), 201)


# ---- Reports

@suite.case("GET /reports/progress: shape and numbers", group="Reports", needs=["GET /reports/progress", "POST /boards"])
def report():
    """Checks every number on a board with known tasks."""
    user = staff_user()
    team, board = make_board(user)

    def day(offset):
        """Returns a date relative to today."""
        return str(TODAY + datetime.timedelta(offset))
    for fields in ({"due_date": day(-1)}, {"due_date": day(0)}, {"due_date": day(7)}, {"due_date": day(8)},
                   {"due_date": day(-1), "status": "done", "priority": "high"}):
        make_task(user, board_id=board["id"], **fields)
    for query in (f"board_id={board['id']}", f"team_id={team['id']}"):
        body = shape(expect(api.get(f"/reports/progress?{query}", admin["token"]), 200).json, REPORT)
        numbers = tuple(body[key] for key in ("total", "completed", "completion_percent", "overdue", "due_soon"))
        assert numbers == (5, 1, 20, 1, 2), numbers
        assert body["by_status"] == {"todo": 4, "in_progress": 0, "in_review": 0, "done": 1}
        assert body["by_priority"] == {"low": 0, "medium": 4, "high": 1}
        assert [(row["email"], row["total"], row["completed"], row["overdue"]) for row in body["by_assignee"]] == [(user["email"], 5, 1, 1)]
        dates = [row["date"] for row in body["daily"]]
        assert dates == [day(offset) for offset in range(-29, 1)], f"daily covers {dates[0]} to {dates[-1]}, {len(dates)} days"
        assert (body["daily"][-1]["created"], body["daily"][-1]["completed"]) == (5, 1)


@suite.case("A report on an empty board is all zeros", group="Reports", needs=["GET /reports/progress", "POST /boards"])
def report_empty():
    """Checks for a division by zero."""
    _, board = make_board()
    body = shape(expect(api.get(f"/reports/progress?board_id={board['id']}", admin["token"]), 200).json, REPORT)
    assert body["total"] == 0 and body["completion_percent"] == 0
    expect(api.get("/reports/progress?team_id=x", admin["token"]), 400, "validation_error")


# ---- Browser rules

@suite.case("CORS preflight allows every method that has a route", group="Browser")
def cors_methods():
    """Sends a preflight for each method that has a route."""
    used = {route.split()[0] for route in suite.routes}
    assert {"GET", "POST", "PATCH"} <= used
    for method in sorted(used):
        reply = api.call("OPTIONS", "/tasks", headers={
            "Origin": "http://localhost:5174", "Access-Control-Request-Method": method,
            "Access-Control-Request-Headers": "authorization,content-type"})
        assert method in reply.headers.get("Access-Control-Allow-Methods", ""), f"{method} is not allowed: {dict(reply.headers)}"


def main():
    """Starts a server, runs the cases and stops the server."""
    global api, admin
    options = argparse.ArgumentParser()
    options.add_argument("--only")
    options.add_argument("--port", type=int, default=8094)
    choice = options.parse_args()
    ensure_database()
    server = Server(choice.port).start()
    try:
        api = server.api
        use_for_sign_in(api)
        expect(api.post("/seed/users"), 200)
        admin = add_users(1, "admin")[0]
        suite.load_routes(api)
        return suite.run(only=choice.only)
    finally:
        server.stop()


if __name__ == "__main__":
    sys.exit(main())
