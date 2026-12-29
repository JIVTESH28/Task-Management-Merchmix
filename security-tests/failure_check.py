"""Cuts and slows Postgres and Redis behind small proxies, and checks shutdown and dropped clients.

The shared containers are never stopped. Each case runs its own server.
Usage: python3 security-tests/failure_check.py [--only TEXT]
"""

import argparse
import itertools
import select
import signal
import socket
import subprocess
import sys
import threading
import time
import uuid

from harness import (DB_NAME, DB_PASSWORD, DB_PORT, DB_USER, HOST, REDIS_URL, Server, Suite, add_users, ensure_database,
                     expect, in_parallel, sql, task_sql, use_for_sign_in)

suite = Suite("Failure check")
ports = itertools.count(8110)
port_lock = threading.Lock()
REDIS_PORT, REDIS_DB = REDIS_URL.rsplit(":", 1)[1].split("/")
admin = None


class Proxy:
    """TCP proxy that can pass traffic, refuse it, or accept it and stay silent."""

    def __init__(self, target_port):
        """Starts passing traffic from a free local port to the target."""
        self.target_port, self.mode, self.pairs = target_port, "pass", set()
        self.lock = threading.Lock()
        with socket.socket() as probe:
            probe.bind((HOST, 0))
            self.port = probe.getsockname()[1]
        self.listener = None
        self.listen()

    def listen(self):
        """Opens the listening socket and accepts in the background."""
        self.listener = socket.create_server((HOST, self.port), backlog=128)
        threading.Thread(target=self.accept, args=(self.listener,), daemon=True).start()

    def accept(self, listener):
        """Starts one thread per connection until the listener closes."""
        while True:
            try:
                ready, _, _ = select.select([listener], [], [], 0.1)
                if listener is not self.listener:
                    return
                if ready:
                    client, _ = listener.accept()
                    threading.Thread(target=self.pump, args=(client,), daemon=True).start()
            except (OSError, ValueError):
                return

    def pump(self, client):
        """Copies bytes both ways. In silent mode nothing is copied."""
        try:
            upstream = socket.create_connection((HOST, self.target_port))
        except OSError:
            client.close()
            return
        pair = (client, upstream)
        with self.lock:
            self.pairs.add(pair)
        try:
            while True:
                if self.mode == "silent":
                    time.sleep(0.05)
                    continue
                ready, _, _ = select.select(pair, [], [], 0.1)
                for source in ready:
                    if self.mode == "silent":
                        break
                    data = source.recv(65536)
                    if not data:
                        return
                    (upstream if source is client else client).sendall(data)
        except (OSError, ValueError):
            pass
        finally:
            with self.lock:
                self.pairs.discard(pair)
            client.close(), upstream.close()

    def cut(self):
        """Closes every connection and refuses new ones."""
        listener, self.listener = self.listener, None
        listener.close()
        with self.lock:
            pairs = list(self.pairs)
        for pair in pairs:
            for link in pair:
                try:
                    link.shutdown(socket.SHUT_RDWR)
                except OSError:
                    pass

    def silence(self):
        """Keeps connections open but stops all traffic."""
        self.mode = "silent"

    def restore(self):
        """Passes traffic again."""
        self.mode = "pass"
        if self.listener is None:
            self.listen()

    def count(self):
        """Returns the number of open connections."""
        with self.lock:
            return len(self.pairs)


class Stack:
    """A server with its own Postgres and Redis proxies."""

    def __init__(self, **settings):
        """Prepares both proxies and the server settings."""
        self.postgres, self.redis = Proxy(int(DB_PORT)), Proxy(int(REDIS_PORT))
        with port_lock:
            port = next(ports)
        self.server = Server(port, **{
            "DATABASE_URL": f"postgres://{DB_USER}:{DB_PASSWORD}@{HOST}:{self.postgres.port}/{DB_NAME}",
            "REDIS_URL": f"redis://{HOST}:{self.redis.port}/{REDIS_DB}",
            "DB_ACQUIRE_TIMEOUT_SECS": "2", **settings})
        self.api = self.server.api

    def __enter__(self):
        """Starts the server."""
        self.server.start()
        return self

    def __exit__(self, *_):
        """Stops the server and closes the proxies."""
        self.postgres.restore(), self.redis.restore()
        self.server.stop()
        self.postgres.cut(), self.redis.cut()


def case(group, name):
    """Shorthand for adding a case to a group."""
    return suite.case(name, group=group)


def person_with_task():
    """Returns a new staff user and the ID of their one task."""
    user = add_users(1)[0]
    identity, statement = task_sql(admin["id"], user["id"], "Before")
    sql(statement)
    assert user["token"]
    return user, identity


def my_list(api, user, within_ms=2500):
    """Reads the user's list and returns (hit, titles)."""
    reply = expect(api.get("/tasks/view-my-tasks", user["token"]), 200)
    assert reply.ms < within_ms, f"the list took {reply.ms:.0f} ms"
    return reply.json["cache"]["hit"], [row["title"] for row in reply.json["tasks"]]


def wait_for(check, seconds, what):
    """Repeats the check until it is true. Returns the seconds it took."""
    started = time.perf_counter()
    while time.perf_counter() - started < seconds:
        if check():
            return time.perf_counter() - started
        time.sleep(0.1)
    raise AssertionError(f"{what} did not happen within {seconds} seconds")


def redis_outage(fail):
    """Breaks Redis, reads and edits meanwhile, restores it, and checks for stale data."""
    with Stack() as stack:
        user, task = person_with_task()
        my_list(stack.api, user)
        assert my_list(stack.api, user) == (True, ["Before"]), "the list was not cached to begin with"
        fail(stack.redis)
        for _ in range(3):
            assert my_list(stack.api, user) == (False, ["Before"])
        assert expect(stack.api.get("/health"), 200).json["redis"] == "down"
        expect(stack.api.login(user["email"]), 200)
        expect(stack.api.patch(f"/tasks/{task}", {"title": "After"}, admin["token"]), 200)
        assert my_list(stack.api, user) == (False, ["After"])
        stack.redis.restore()
        titles = []

        def cached_again():
            """Reads the list, remembers the titles, and reports a cache hit."""
            hit, found = my_list(stack.api, user)
            titles.append(found)
            return hit
        seconds = wait_for(cached_again, 10, "caching")
        suite.note(f"Caching resumed {seconds:.1f} seconds after Redis returned.")
        assert all(found == ["After"] for found in titles), "after Redis returned, the list showed the title from before the edit"


@case("Redis", "Redis refuses connections: lists load, caching resumes, no stale data")
def redis_down():
    """Runs the outage with closed connections."""
    redis_outage(Proxy.cut)


@case("Redis", "Redis stops answering: lists load, caching resumes, no stale data")
def redis_silent():
    """Runs the outage with silent connections."""
    redis_outage(Proxy.silence)


@case("Redis", "The server starts while Redis is down")
def redis_down_at_start():
    """Starts without Redis and connects later."""
    stack = Stack()
    stack.redis.cut()
    with stack:
        user, _ = person_with_task()
        assert my_list(stack.api, user) == (False, ["Before"])
        stack.redis.restore()
        wait_for(lambda: my_list(stack.api, user)[0], 10, "caching")


@case("Redis", "Failed logins are still limited while Redis is down")
def limiter_without_redis():
    """Fails 15 logins without Redis."""
    with Stack() as stack:
        stack.redis.cut()
        statuses = [stack.api.login("admin@example.com", "wrong").status for _ in range(15)]
        assert 429 in statuses, "15 wrong passwords for one account were all checked, so guessing is unlimited"


def postgres_outage(fail):
    """Breaks Postgres, checks for a quick 503, restores it and checks recovery."""
    with Stack() as stack:
        user, _ = person_with_task()
        my_list(stack.api, user)
        fail(stack.postgres)
        calls = [lambda: stack.api.get("/users", admin["token"]), lambda: stack.api.get("/health"),
                 lambda: stack.api.login(user["email"]), lambda: stack.api.get("/notifications", user["token"]),
                 lambda: stack.api.post("/tasks", {"title": "x"}, admin["token"])]
        for call in calls + calls:
            reply = expect(call(), 503, "unavailable")
            assert reply.ms < 3500, f"503 after {reply.ms:.0f} ms, but the timeout is 2000 ms"
        stack.postgres.restore()
        seconds = wait_for(lambda: stack.api.get("/health").status == 200, 10, "recovery")
        suite.note(f"The API worked again {seconds:.1f} seconds after Postgres returned.")
        for call in calls:
            assert call().status in (200, 201), "a request failed after recovery"


@case("Postgres", "Postgres refuses connections: quick 503, then recovery without a restart")
def postgres_down():
    """Runs the outage with closed connections."""
    postgres_outage(Proxy.cut)


@case("Postgres", "Postgres stops answering: quick 503, then recovery without a restart")
def postgres_silent():
    """Runs the outage with silent connections."""
    postgres_outage(Proxy.silence)


@case("Postgres", "A cached list gives a clean answer while Postgres is down")
def postgres_down_cached():
    """Reads a cached list during an outage."""
    with Stack() as stack:
        user, _ = person_with_task()
        my_list(stack.api, user)
        stack.postgres.cut()
        reply = stack.api.get("/tasks/view-my-tasks", user["token"])
        suite.note(f"With Postgres down, a cached task list gives {reply.status}.")
        assert reply.status in (200, 503) and reply.ms < 3500, reply


@case("Postgres", "Missing at startup: the server stops with a clear message and no password")
def postgres_missing():
    """Starts without Postgres and waits for the process to give up."""
    stack = Stack()
    stack.postgres.cut()
    started = time.perf_counter()
    process = stack.server.launch().process
    try:
        code = process.wait(75)
    except subprocess.TimeoutExpired:
        raise AssertionError("still running after 75 seconds without Postgres")
    finally:
        stack.server.stop()
    log = stack.server.log()
    suite.note(f"Without Postgres the server stopped after {time.perf_counter() - started:.0f} seconds.")
    assert code != 0 and "Postgres" in log, f"exit code {code}: {log[-500:]}"
    assert DB_PASSWORD not in log, "the database password is in the message"


@case("Postgres", "Late at startup: the server waits and then starts")
def postgres_late():
    """Makes Postgres available three seconds after the server starts."""
    stack = Stack()
    stack.postgres.cut()
    threading.Timer(3, stack.postgres.restore).start()
    stack.server.launch()
    try:
        def healthy():
            """Reports whether the server answers, failing if it has stopped."""
            assert stack.server.process.poll() is None, "the server stopped instead of waiting: " + stack.server.log()[-300:]
            try:
                return stack.api.get("/health").status == 200
            except OSError:
                return False
        wait_for(healthy, 30, "startup")
    finally:
        stack.server.stop()


def open_files(process):
    """Returns the number of open files and sockets of the process."""
    listing = subprocess.run(["lsof", "-nP", "-p", str(process.pid)], capture_output=True, text=True).stdout
    return len(listing.splitlines()) - 1


def drop_clients(port, user, count):
    """Sends requests and closes each socket without reading the answer."""
    login = ('{"email":"%s@test.local","password":"wrong"}' % uuid.uuid4().hex).encode()
    requests = [
        f"GET /tasks/view-my-tasks HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {user['token']}\r\n\r\n".encode(),
        f"GET /users HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {admin['token']}\r\n\r\n".encode(),
        b"POST /auth/login HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: %d\r\n\r\n" % len(login) + login,
        b"POST /auth/login HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: 500\r\n\r\n{",
    ]

    def drop(number):
        """Opens, sends and closes one connection."""
        with socket.create_connection((HOST, port), timeout=10) as link:
            link.sendall(requests[number % len(requests)])
            time.sleep(0.002 * (number % 10))
    in_parallel([lambda number=number: drop(number) for number in range(count)], 50)


@case("Clients", "500 clients that vanish leave no connection or file open")
def dropped_clients():
    """Compares open connections and files before and after the clients vanish."""
    with Stack() as stack:
        user, _ = person_with_task()

        def level():
            """Returns open Postgres connections, Redis connections and files."""
            return stack.postgres.count(), stack.redis.count(), open_files(stack.server.process)

        def warm_up():
            """Makes the pool open as many connections as it wants."""
            in_parallel([lambda: stack.api.get("/users", admin["token"])] * 200, 50)
        warm_up()
        time.sleep(1)
        before = level()
        drop_clients(stack.server.port, user, 500)
        time.sleep(1)
        kept = stack.postgres.count()
        warm_up()
        now = []

        def settled():
            """Reports whether every count is back to the starting level."""
            now[:] = level()
            return all(after <= start for after, start in zip(now, before))
        try:
            wait_for(settled, 15, "return to the starting level")
        except AssertionError as problem:
            raise AssertionError(f"{problem}: Postgres, Redis, files were {before} and are {tuple(now)}")
        suite.note(f"Before and after 500 dropped clients: Postgres, Redis, files {before} and {tuple(now)}. "
                   f"Right after the drop, {kept} Postgres connections were left.")
        assert stack.postgres.count() <= 10
        expect(stack.api.get("/users", admin["token"]), 200)


@case("Shutdown", "Running requests finish and the process exits")
def shutdown_in_traffic():
    """Stops the server while logins and reads are running."""
    with Stack() as stack:
        user, _ = person_with_task()
        idle = socket.create_connection((HOST, stack.server.port))
        idle.sendall(b"GET /health HTTP/1.1\r\nHost: x\r\n\r\n")
        broken, statuses = [], []

        def work(call):
            """Repeats a request until the server refuses new connections."""
            while True:
                link = socket.socket()
                link.settimeout(20)
                try:
                    link.connect((HOST, stack.server.port))
                except OSError:
                    return
                stopping = stopped.is_set()
                with link:
                    try:
                        link.sendall(call)
                        data = link.recv(65536)
                    except OSError:
                        data = b""
                if data:
                    statuses.append(data.split(b" ", 2)[1])
                elif not stopping:
                    broken.append(call[:30])
                if stopping and not data:
                    return
        stopped = threading.Event()
        body = b'{"email":"%s","password":"wrong"}'
        read = f"GET /tasks/view-my-tasks HTTP/1.1\r\nHost: x\r\nConnection: close\r\nAuthorization: Bearer {user['token']}\r\n\r\n".encode()
        logins = [body % f"{uuid.uuid4().hex}@test.local".encode() for _ in range(20)]
        calls = [read] * 10 + [b"POST /auth/login HTTP/1.1\r\nHost: x\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: %d\r\n\r\n%s" % (len(b), b) for b in logins]
        workers = [threading.Thread(target=work, args=(call,)) for call in calls]
        for worker in workers:
            worker.start()
        time.sleep(1)
        stopped.set()
        started = time.perf_counter()
        stack.server.process.send_signal(signal.SIGTERM)
        try:
            code = stack.server.process.wait(10)
        except subprocess.TimeoutExpired:
            raise AssertionError("still running 10 seconds after SIGTERM")
        seconds = time.perf_counter() - started
        for worker in workers:
            worker.join(25)
        idle.close()
        suite.note(f"The server stopped {seconds:.1f} seconds after SIGTERM, with {len(statuses)} requests answered.")
        assert code == 0, f"exit code {code}"
        assert not broken, f"{len(broken)} requests sent before the stop got no answer"
        assert set(statuses) <= {b"200", b"401", b"429"}, set(statuses)


@case("Shutdown", "A client that never finishes its request cannot block the exit")
def shutdown_with_slow_client():
    """Stops the server while half a header and half a body are open."""
    with Stack() as stack:
        links = [socket.create_connection((HOST, stack.server.port)) for _ in range(2)]
        links[0].sendall(b"GET /health HTTP/1.1\r\nHost: x\r\nX-Slow: ")
        links[1].sendall(b"POST /auth/login HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: 100\r\n\r\n{")
        time.sleep(0.5)
        stack.server.process.send_signal(signal.SIGTERM)
        started = time.perf_counter()
        try:
            stack.server.process.wait(40)
        except subprocess.TimeoutExpired:
            raise AssertionError("still running 40 seconds after SIGTERM because of two half-sent requests")
        finally:
            for link in links:
                link.close()
        seconds = time.perf_counter() - started
        suite.note(f"With two half-sent requests open, stopping took {seconds:.1f} seconds.")
        assert seconds < 10, f"stopping took {seconds:.0f} seconds, but Docker kills the process after 10"


def main():
    """Prepares the test users and runs every case with its own server."""
    global admin
    options = argparse.ArgumentParser()
    options.add_argument("--only")
    choice = options.parse_args()
    ensure_database()
    seeder = Server(8095).start()
    try:
        expect(seeder.api.post("/seed/users"), 200)
        use_for_sign_in(seeder.api)
        admin = add_users(1, "admin")[0]
        assert admin["token"]
        return suite.run(workers=5, only=choice.only)
    finally:
        seeder.stop()


if __name__ == "__main__":
    sys.exit(main())
