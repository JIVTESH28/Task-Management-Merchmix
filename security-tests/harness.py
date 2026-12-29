"""Shared tools for the API, security and load checks: servers, HTTP, tokens, SQL and results."""

import urllib.parse
import base64
import concurrent.futures
import hashlib
import hmac
import http.client
import json
import os
import re
import resource
import secrets
import socket
import subprocess
import sys
import tempfile
import threading
import time
import traceback
import uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HOST = "127.0.0.1"
DB_CONTAINER = os.environ.get("TEST_DB_CONTAINER", "taskapp-db-1")
DB_USER = os.environ.get("TEST_DB_USER", "taskapp")
DB_PASSWORD = os.environ.get("TEST_DB_PASSWORD", "taskapp_local")
DB_PORT = os.environ.get("TEST_DB_PORT", "5433")
DB_NAME = os.environ.get("TEST_DB_NAME", "taskapp_test")
REDIS_URL = os.environ.get("TEST_REDIS_URL", "redis://localhost:6380/5")
SERVER_BINARY = os.environ.get("TASKAPP_BIN", str(ROOT / "backend/target/release/taskapp"))
# Scripts running side by side share the seeded users, so they need the same password.
PASSWORD = "Test-Pass-7f3a9c21d4"
JWT_SECRET = secrets.token_hex(32)
OTP_SECRET = secrets.token_hex(32)
GENERAL_ID = "00000000-0000-0000-0000-000000000001"

if not DB_NAME.endswith("_test"):
    sys.exit("TEST_DB_NAME must end with _test, so real data is never touched.")


def sql(statement):
    """Runs SQL in the test database. Returns the rows as lists of strings."""
    command = ["docker", "exec", "-i", DB_CONTAINER, "psql", "-U", DB_USER, "-d", DB_NAME,
               "-qAt", "-F", "\x1f", "-v", "ON_ERROR_STOP=1"]
    done = subprocess.run(command, input=statement, capture_output=True, text=True, timeout=120)
    if done.returncode:
        raise RuntimeError("SQL failed: " + done.stderr.strip())
    return [line.split("\x1f") for line in done.stdout.splitlines()]


def scalar(statement):
    """Returns the first column of the first row as a string."""
    return sql(statement)[0][0]


def ensure_database():
    """Creates the test database if it does not exist."""
    base = ["docker", "exec", DB_CONTAINER, "psql", "-U", DB_USER, "-d", "postgres", "-qAt", "-c"]
    found = subprocess.run(base + [f"SELECT 1 FROM pg_database WHERE datname = '{DB_NAME}'"],
                           capture_output=True, text=True, check=True).stdout.strip()
    if not found:
        subprocess.run(base + [f'CREATE DATABASE "{DB_NAME}"'], check=True)


class AddressCounterReset:
    """Keeps the failed-login counter of the test address at zero while in use.

    All cases share one address, so together they would reach its limit.
    """

    def __init__(self):
        """Reads the address of the test Redis database."""
        self.url = urllib.parse.urlparse(REDIS_URL)
        self.stopped = threading.Event()
        self.thread = threading.Thread(target=self.work, daemon=True)

    def work(self):
        """Deletes the counter about 20 times a second until stopped."""
        script = "for _, k in ipairs(redis.call('KEYS', '*login-failures:*')) do redis.call('DEL', k) end return 1"
        with socket.create_connection((self.url.hostname, self.url.port), timeout=5) as connection:
            self.send(connection, "SELECT", self.url.path.strip("/") or "0")
            while True:
                self.send(connection, "EVAL", script, "0")
                if self.stopped.wait(0.05):
                    return

    @staticmethod
    def send(connection, *words):
        """Sends one Redis command and fails on an error answer."""
        parts = "".join(f"${len(word.encode())}\r\n{word}\r\n" for word in words)
        connection.sendall(f"*{len(words)}\r\n{parts}".encode())
        answer = connection.recv(4096)
        assert not answer.startswith(b"-"), answer

    def __enter__(self):
        """Starts clearing the counter."""
        self.thread.start()
        return self

    def __exit__(self, *_):
        """Clears the counter once more and stops."""
        self.stopped.set()
        self.thread.join()


class Reply:
    """One HTTP response with its body, parsed JSON and duration in milliseconds."""

    def __init__(self, status, headers, raw, elapsed_ms):
        """Stores the response and parses the body when it is JSON."""
        self.status, self.headers, self.raw, self.ms = status, headers, raw, elapsed_ms
        try:
            self.json = json.loads(raw) if raw else None
        except ValueError:
            self.json = None

    @property
    def code(self):
        """Returns the contract error code, or None."""
        error = self.json.get("error") if isinstance(self.json, dict) else None
        return error.get("code") if isinstance(error, dict) else None

    def __repr__(self):
        """Returns the status and the start of the body."""
        return f"{self.status} {self.raw[:200]!r}"


class Api:
    """HTTP client for one local server. Keeps one connection per thread."""

    def __init__(self, port):
        """Remembers the port."""
        self.port = port
        self.local = threading.local()

    def call(self, method, path, body=None, token=None, headers=None, raw=None, timeout=40):
        """Sends one request and returns a Reply. `raw` replaces the JSON body."""
        sent = dict(headers or {})
        data = raw
        if raw is None and body is not None:
            data = json.dumps(body).encode()
        if data is not None:
            sent.setdefault("Content-Type", "application/json")
        if token:
            sent["Authorization"] = f"Bearer {token}"
        for attempt in (0, 1):
            connection = getattr(self.local, "connection", None)
            reused = connection is not None
            if not reused:
                connection = http.client.HTTPConnection(HOST, self.port, timeout=timeout)
                self.local.connection = connection
            started = time.perf_counter()
            try:
                connection.request(method, path, body=data, headers=sent)
                answer = connection.getresponse()
                payload = answer.read()
            except (ConnectionError, http.client.HTTPException, socket.timeout):
                connection.close()
                self.local.connection = None
                if reused and attempt == 0:
                    continue
                raise
            if answer.will_close:
                connection.close()
                self.local.connection = None
            elapsed = (time.perf_counter() - started) * 1000
            return Reply(answer.status, answer.headers, payload, elapsed)

    def get(self, path, token=None, **options):
        """Sends GET."""
        return self.call("GET", path, token=token, **options)

    def post(self, path, body=None, token=None, **options):
        """Sends POST with a JSON body."""
        return self.call("POST", path, body, token, **options)

    def patch(self, path, body=None, token=None, **options):
        """Sends PATCH with a JSON body."""
        return self.call("PATCH", path, body, token, **options)

    def delete(self, path, token=None, **options):
        """Sends DELETE."""
        return self.call("DELETE", path, token=token, **options)

    def login(self, email, password=None, **options):
        """Tries to sign in and returns the reply."""
        return self.post("/auth/login", {"email": email, "password": password or PASSWORD}, **options)

    def socket_send(self, data, wait=5.0):
        """Sends raw bytes on a new socket and returns what comes back before `wait` or a close."""
        with socket.create_connection((HOST, self.port), timeout=wait) as link:
            link.sendall(data)
            chunks = []
            try:
                while True:
                    chunk = link.recv(65536)
                    if not chunk:
                        break
                    chunks.append(chunk)
            except (socket.timeout, ConnectionError):
                pass
            return b"".join(chunks)


class Server:
    """One local copy of the API with its own port and log file."""

    def __init__(self, port, **overrides):
        """Prepares the environment. Overrides set to None are left out."""
        self.port = port
        self.api = Api(port)
        self.log_path = Path(tempfile.mkdtemp(prefix="taskapp-test-")) / f"server-{port}.log"
        settings = {
            "APP_ENV": "development", "APP_HOST": HOST, "APP_PORT": str(port),
            "RUST_LOG": "info,tower_http=info",
            "CORS_ORIGINS": "http://localhost:3000,http://localhost:5174",
            "DATABASE_URL": f"postgres://{DB_USER}:{DB_PASSWORD}@localhost:{DB_PORT}/{DB_NAME}",
            "DB_MAX_CONNECTIONS": "10", "DB_MIN_CONNECTIONS": "1", "DB_ACQUIRE_TIMEOUT_SECS": "5",
            "REDIS_URL": REDIS_URL, "REDIS_KEY_PREFIX": f"test-{secrets.token_hex(4)}:",
            "CACHE_TTL_SECS": "60", "JWT_SECRET": JWT_SECRET, "JWT_TTL_SECS": "900", "REFRESH_TTL_SECS": "604800",
            "OTP_HMAC_SECRET": OTP_SECRET, "OTP_TTL_SECS": "300", "OTP_MAX_ATTEMPTS": "5",
            "SEED_ADMIN_PASSWORD": PASSWORD, "SEED_BOND_PASSWORD": PASSWORD,
        }
        settings.update(overrides)
        self.settings = {key: value for key, value in settings.items() if value is not None}
        self.process = None

    def launch(self):
        """Starts the process without waiting for it to answer."""
        with socket.socket() as probe:
            if probe.connect_ex((HOST, self.port)) == 0:
                sys.exit(f"Port {self.port} is already in use.")
        limit = resource.getrlimit(resource.RLIMIT_NOFILE)
        if limit[0] < 10240 and limit[0] != resource.RLIM_INFINITY:
            resource.setrlimit(resource.RLIMIT_NOFILE, (min(10240, limit[1]), limit[1]))
        environment = {"PATH": os.environ["PATH"], "HOME": os.environ["HOME"], **self.settings}
        self.process = subprocess.Popen([SERVER_BINARY], env=environment, cwd=self.log_path.parent,
                                        stdout=open(self.log_path, "wb"), stderr=subprocess.STDOUT)
        return self

    def start(self):
        """Starts the process and waits until /health answers."""
        self.launch()
        for _ in range(150):
            if self.process.poll() is not None:
                raise RuntimeError(f"Server on {self.port} stopped at startup:\n{self.log()[-2000:]}")
            try:
                if self.api.get("/health").status == 200:
                    return self
            except OSError:
                pass
            time.sleep(0.1)
        raise RuntimeError(f"Server on {self.port} did not become healthy")

    def log(self):
        """Returns everything the server has written so far."""
        return self.log_path.read_text(errors="replace")

    def stop(self):
        """Stops the process."""
        if self.process and self.process.poll() is None:
            self.process.terminate()
            try:
                self.process.wait(15)
            except subprocess.TimeoutExpired:
                self.process.kill()


def b64(data):
    """Returns URL-safe base64 without padding."""
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode()


def make_jwt(claims, secret=None, header=None, signature=None):
    """Builds a JWT signed with HS256 unless the header or signature says otherwise."""
    header = header or {"alg": "HS256", "typ": "JWT"}
    body = b64(json.dumps(header).encode()) + "." + b64(json.dumps(claims).encode())
    if signature is None:
        digest = {"HS384": hashlib.sha384, "HS512": hashlib.sha512}.get(header.get("alg"), hashlib.sha256)
        key = (JWT_SECRET if secret is None else secret).encode()
        signature = b64(hmac.new(key, body.encode(), digest).digest())
    return f"{body}.{signature}"


def jwt_part(token, index):
    """Returns the decoded header (0) or claims (1) of a JWT."""
    part = token.split(".")[index]
    return json.loads(base64.urlsafe_b64decode(part + "=" * (-len(part) % 4)))


def refresh_cookie(reply):
    """Returns the refresh token set by the reply, or None. An emptied cookie gives an empty string."""
    for line in reply.headers.get_all("Set-Cookie") or []:
        if line.startswith("taskapp_refresh="):
            return line.split(";")[0].split("=", 1)[1]
    return None


class Session:
    """The access token and refresh token of one sign-in."""

    def __init__(self, reply):
        """Reads both tokens from a verify or refresh reply."""
        self.access, self.refresh = reply.json["access_token"], refresh_cookie(reply)
        issued_tokens.update(token for token in (self.access, self.refresh) if token)


issued_tokens = set()
issued_codes = set()
sign_in_api = None


def use_for_sign_in(api):
    """Chooses the development server that signs test users in."""
    global sign_in_api
    sign_in_api = api


def start_login(user, api=None):
    """Sends the password and reads the emailed code. Returns (challenge ID, code)."""
    api = api or sign_in_api
    body = expect(api.login(user["email"]), 200).json
    mail = expect(api.get(f"/dev/email-logs/latest?email={user['email']}"), 200).json
    assert mail["login_challenge_id"] == body["login_challenge_id"], "the newest email is for another login"
    issued_codes.add(mail["code"])
    return body["login_challenge_id"], mail["code"]


def sign_in(user, api=None):
    """Signs in with password and code. Returns a Session."""
    api = api or sign_in_api
    challenge, code = start_login(user, api)
    return Session(expect(api.post("/auth/verify-2fa", {"login_challenge_id": challenge, "code": code}), 200))


class User(dict):
    """A test user. `user["token"]` signs in on first use and then keeps the access token."""

    def __init__(self, *values, **fields):
        """Stores the fields and a lock for the first sign-in."""
        super().__init__(*values, **fields)
        self.lock = threading.Lock()

    def __missing__(self, key):
        """Signs in when the token is first needed."""
        if key != "token":
            raise KeyError(key)
        with self.lock:
            if "token" not in self:
                self["token"] = sign_in(self).access
        return self["token"]


def new_user(role="staff", name=None):
    """Returns a user record with a fresh ID and unique email. Nothing is stored."""
    identity = str(uuid.uuid4())
    return User(id=identity, role=role, name=name or f"User {identity[:6]}", email=f"u{identity[:12]}@test.local")


def user_sql(*users, team=GENERAL_ID):
    """Returns SQL storing the users with the known password and adding them to the team."""
    rows = ",".join(f"('{u['id']}','{u['name']}','{u['email']}','{u['role']}'::user_role)" for u in users)
    members = "" if team is None else (
        f"INSERT INTO team_members (team_id, user_id) VALUES "
        + ",".join(f"('{team}','{u['id']}')" for u in users) + ";")
    return (f"INSERT INTO users (id, full_name, email, role, hashed_password) "
            f"SELECT v.id::uuid, v.n, v.e, v.r, s.hashed_password "
            f"FROM (VALUES {rows}) v(id,n,e,r), users s WHERE s.email = 'admin@example.com';" + members)


def add_users(count, role="staff", team=GENERAL_ID):
    """Stores `count` new users and returns them."""
    users = [new_user(role) for _ in range(count)]
    sql(user_sql(*users, team=team))
    return users


def task_sql(owner_id, assignee_id=None, title="Task", **columns):
    """Returns (id, SQL) for one stored task. Extra columns are quoted as text."""
    identity = str(uuid.uuid4())
    values = {"id": identity, "title": title, "created_by_id": owner_id, **columns}
    if assignee_id:
        values["assigned_to_id"] = assignee_id
    names = ",".join(values)
    quoted = ",".join("'" + str(value).replace("'", "''") + "'" for value in values.values())
    return identity, f"INSERT INTO tasks ({names}) VALUES ({quoted});"


def percentile(values, share):
    """Returns the value at the given share of the sorted list."""
    ordered = sorted(values)
    return ordered[min(len(ordered) - 1, int(len(ordered) * share))]


def in_parallel(jobs, workers=32):
    """Runs the callables at the same time and returns their results in order."""
    with concurrent.futures.ThreadPoolExecutor(min(workers, len(jobs))) as pool:
        return [future.result() for future in [pool.submit(job) for job in jobs]]


class Unavailable(Exception):
    """Raised when a feature a case needs does not exist yet."""


class Suite:
    """Collects cases, runs them, and prints pass, fail or not available for each."""

    def __init__(self, title):
        """Starts an empty suite."""
        self.title, self.cases, self.results, self.notes = title, [], [], []
        self.routes = set()

    def case(self, name, needs=(), alone=False, group=""):
        """Decorator adding a case. `needs` lists routes such as 'POST /tasks'."""
        def register(function):
            """Stores the case and returns the function unchanged."""
            self.cases.append((group, name, tuple(needs), alone, function))
            return function
        return register

    def note(self, text):
        """Records a measurement that is neither a pass nor a fail."""
        self.notes.append(text)

    def load_routes(self, api):
        """Reads the list of existing routes from the OpenAPI document."""
        paths = api.get("/api-docs/openapi.json").json["paths"]
        self.routes = {f"{method.upper()} {path}" for path, item in paths.items() for method in item}

    def has(self, *routes):
        """Reports whether every route exists."""
        wanted = {re.sub(r"\{[^}]*\}", "{}", route) for route in routes}
        return wanted <= {re.sub(r"\{[^}]*\}", "{}", route) for route in self.routes}

    def run_one(self, case):
        """Runs one case and stores its outcome."""
        group, name, needs, _, function = case
        started = time.perf_counter()
        missing = [route for route in needs if not self.has(route)]
        if missing:
            outcome, detail = "N/A", "not available yet: " + ", ".join(missing)
        else:
            try:
                function()
                outcome, detail = "PASS", ""
            except Unavailable as reason:
                outcome, detail = "N/A", f"not available yet: {reason}"
            except AssertionError as problem:
                outcome, detail = "FAIL", str(problem) or traceback.format_exc(limit=-1)
            except Exception as problem:
                where = traceback.extract_tb(problem.__traceback__)[-1]
                outcome = "FAIL"
                detail = f"{type(problem).__name__}: {problem} ({Path(where.filename).name}:{where.lineno})"
        self.results.append((group, name, outcome, detail, time.perf_counter() - started))

    def run(self, workers=6, only=None):
        """Runs shared cases in parallel, then the ones that need a quiet server. Returns the exit code.

        Cases marked `counts_address` run last, with the address counter left alone.
        """
        chosen = [case for case in self.cases if not only or only in f"{case[0]} {case[1]}"]
        counting = [case for case in chosen if getattr(case[4], "counts_address", False)]
        others = [case for case in chosen if case not in counting]
        with AddressCounterReset():
            with concurrent.futures.ThreadPoolExecutor(workers) as pool:
                list(pool.map(self.run_one, [case for case in others if not case[3]]))
            for case in others:
                if case[3]:
                    self.run_one(case)
        for case in counting:
            self.run_one(case)
        return self.report()

    def report(self):
        """Prints every result and the totals. Returns 1 if anything failed."""
        order = {(case[0], case[1]): index for index, case in enumerate(self.cases)}
        self.results.sort(key=lambda row: order.get(row[:2], len(order)))
        previous = None
        for group, name, outcome, detail, seconds in self.results:
            if group != previous:
                print(f"\n## {group}")
                previous = group
            print(f"[{outcome:4}] {name}" + (f"\n         {detail[:600]}" if detail else ""))
        for text in self.notes:
            print(f"[note] {text}")
        counts = {key: sum(row[2] == key for row in self.results) for key in ("PASS", "FAIL", "N/A")}
        print(f"\n{self.title}: {counts['PASS']} passed, {counts['FAIL']} failed, "
              f"{counts['N/A']} not available yet, {len(self.results)} in total")
        return 1 if counts["FAIL"] else 0


def expect(reply, status, code=None):
    """Asserts the status, and for errors the shared error shape and code. Returns the reply."""
    allowed = status if isinstance(status, (tuple, list, set)) else (status,)
    assert reply.status in allowed, f"expected {status}, got {reply}"
    if reply.status >= 400:
        error = reply.json.get("error") if isinstance(reply.json, dict) else None
        good = (isinstance(error, dict) and set(reply.json) == {"error"} and set(error) == {"code", "message"}
                and all(isinstance(part, str) and part for part in error.values()))
        assert good, f"wrong error shape: {reply}"
        assert reply.headers.get("Content-Type", "").startswith("application/json"), "error is not JSON"
        if code:
            assert error["code"] in ((code,) if isinstance(code, str) else code), f"expected code {code}, got {reply}"
    return reply
