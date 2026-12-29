"""Runs one k6 scenario against a private server and checks the data and connections afterwards.

Usage: python3 load-tests/run.py [smoke|stress|login-burst|session-cost]
"""

import json
import subprocess
import sys
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "security-tests"))

from harness import (DB_CONTAINER, DB_NAME, DB_USER, PASSWORD, Server, add_users, ensure_database, expect,  # noqa: E402
                     in_parallel, percentile, scalar, sql, use_for_sign_in)

USERS, BOARDS, TASKS_EACH, POOL = 1000, 20, 8, 25
TEAM = "00000000-0000-0000-0001-000000000000"
MINE = "email LIKE 'load%@loadtest.local'"

SEED = f"""
BEGIN;
DELETE FROM teams WHERE id = '{TEAM}' AND NOT EXISTS (SELECT 1 FROM tasks t JOIN boards b ON b.id = t.board_id WHERE b.team_id = '{TEAM}');
INSERT INTO users (full_name, email, role, hashed_password)
SELECT 'Load User ' || n, 'load' || lpad(n::text, 4, '0') || '@loadtest.local', 'staff', a.hashed_password
FROM generate_series(1, {USERS}) n, users a WHERE a.email = 'admin@example.com'
ON CONFLICT (email) DO UPDATE SET hashed_password = EXCLUDED.hashed_password;
INSERT INTO teams (id, name) VALUES ('{TEAM}', 'Load test') ON CONFLICT DO NOTHING;
INSERT INTO boards (id, team_id, name)
SELECT ('00000000-0000-0000-0001-' || lpad(n::text, 12, '0'))::uuid, '{TEAM}', 'Load board ' || n
FROM generate_series(1, {BOARDS}) n ON CONFLICT DO NOTHING;
INSERT INTO team_members (team_id, user_id) SELECT '{TEAM}', id FROM users WHERE {MINE} ON CONFLICT DO NOTHING;
DELETE FROM tasks WHERE assigned_to_id IN (SELECT id FROM users WHERE {MINE});
INSERT INTO tasks (title, created_by_id, assigned_to_id, board_id, due_date, position)
SELECT 'Load task ' || k, a.id, u.id,
       ('00000000-0000-0000-0001-' || lpad(((right(split_part(u.email, '@', 1), 4)::int - 1) % {BOARDS} + 1)::text, 12, '0'))::uuid,
       current_date + k, right(split_part(u.email, '@', 1), 4)::int * 1000 + k
FROM users u, users a, generate_series(1, {TASKS_EACH}) k
WHERE u.{MINE} AND a.email = 'admin@example.com';
INSERT INTO notifications (user_id, task_id, message) SELECT assigned_to_id, id, 'You were assigned a task.' FROM tasks WHERE title = 'Load task 1';
COMMIT;
ANALYZE;
"""


class ConnectionWatch:
    """Samples how many Postgres connections the test server uses, once a second. The server connects over TCP, the checks do not."""

    def __init__(self, seconds):
        """Starts one psql session that repeats the count for the given time."""
        query = f"SELECT count(*) FROM pg_stat_activity WHERE datname = '{DB_NAME}' AND client_addr IS NOT NULL"
        script = f"{query} \\watch interval=1 count={seconds}\n"
        self.process = subprocess.Popen(
            ["docker", "exec", "-i", DB_CONTAINER, "psql", "-U", DB_USER, "-d", DB_NAME, "-qAt"],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.process.stdin.write(script)
        self.process.stdin.close()
        self.samples = []
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        """Collects the counts."""
        self.samples.extend(int(line) for line in self.process.stdout if line.strip().isdigit())

    def stop(self):
        """Ends the session and returns the samples."""
        self.process.terminate()
        time.sleep(0.5)
        return self.samples


def check_data(can_move):
    """Compares the stored tasks with the rules. Returns (name, passed, detail) rows."""
    mine = f"assigned_to_id IN (SELECT id FROM users WHERE {MINE})"
    uneven = scalar(f"SELECT count(*) FROM (SELECT 1 FROM users u LEFT JOIN tasks t ON t.assigned_to_id = u.id WHERE u.{MINE} "
                    f"GROUP BY u.id HAVING count(t.id) <> {TASKS_EACH}) x")
    total = scalar(f"SELECT count(*) FROM tasks WHERE {mine}")
    moved = int(scalar(f"SELECT count(*) FROM tasks WHERE {mine} AND updated_at > created_at"))
    rows = [("Every user still has 8 tasks", uneven == "0" and total == str(USERS * TASKS_EACH), f"{total} tasks, {uneven} users differ"),
            ("Tasks were really changed", moved > 0, f"{moved} tasks changed")]
    if can_move:
        broken = scalar(f"SELECT count(*) FROM tasks WHERE {mine} AND (status = 'done') <> (completed_at IS NOT NULL)")
        twins = scalar(f"SELECT count(*) FROM (SELECT 1 FROM tasks WHERE {mine} GROUP BY board_id, status, position HAVING count(*) > 1) x")
        rows += [("completed_at matches the status", broken == "0", f"{broken} tasks differ"),
                 ("No two tasks share a place", twins == "0", f"{twins} places are shared")]
    return rows


def session_cost():
    """Times the user and session lookup made on every request. Returns the exit code.

    A bad task ID fails after the lookup with a good token, and before it with a bad token.
    """
    server = Server(8090, RUST_LOG="warn").start()
    try:
        expect(server.api.post("/seed/users"), 200)
        use_for_sign_in(server.api)
        token = add_users(1)[0]["token"]

        def times(value, status, workers):
            """Sends 2,000 requests and returns their durations."""
            replies = in_parallel([lambda: server.api.patch("/tasks/not-an-id", {"status": "todo"}, value)] * 2000, workers)
            assert {reply.status for reply in replies} == {status}, replies[0]
            return [reply.ms for reply in replies]
        for workers in (1, 50):
            times(token, 400, workers)
            base, full = times("bad", 401, workers), times(token, 400, workers)
            print(f"{workers} at a time: median {percentile(full, .5) - percentile(base, .5):.2f} ms extra, "
                  f"95th percentile {percentile(full, .95):.2f} ms with the lookup and {percentile(base, .95):.2f} ms without")
    finally:
        server.stop()
    return 0


def main():
    """Seeds the data, runs k6, checks everything and prints pass or fail."""
    scenario = sys.argv[1] if len(sys.argv) > 1 else "smoke"
    if scenario == "session-cost":
        ensure_database()
        return session_cost()
    if scenario not in ("smoke", "stress", "login-burst"):
        sys.exit(__doc__)
    ensure_database()
    server = Server(8090, DB_MAX_CONNECTIONS=str(POOL), DB_MIN_CONNECTIONS="5", RUST_LOG="warn").start()
    results = HERE / "results"
    results.mkdir(exist_ok=True)
    try:
        expect(server.api.post("/seed/users"), 200)
        sql(SEED)
        routes = server.api.get("/api-docs/openapi.json").json["paths"]
        missing = [path for path in ("/boards/{id}/tasks", "/tasks/{id}/move", "/reports/progress", "/auth/refresh") if path not in routes]
        watch = ConnectionWatch(400)
        code = subprocess.run(
            ["docker", "run", "--rm", "-i", "-v", f"{HERE}:/work", "-e", "BASE_URL=http://host.docker.internal:8090",
             "-e", f"SCENARIO={scenario}", "-e", f"USER_PASSWORD={PASSWORD}", "--ulimit", "nofile=20000:20000",
             "grafana/k6", "run", "--quiet", "--summary-export", f"/work/results/{scenario}.json", "/work/tasks.js"]).returncode
        samples = watch.stop()
        rows = [("k6 pass marks", code == 0, f"exit code {code}"),
                ("Postgres connections stay within the pool", bool(samples) and max(samples) <= POOL,
                 f"most seen {max(samples, default=0)} of {POOL}, {len(samples)} samples")]
        rows += check_data("/tasks/{id}/move" in routes)
        log = server.log()
        rows.append(("The server logged no errors", " ERROR " not in log, f"{log.count(' ERROR ')} errors, {log.count(' WARN ')} warnings"))
        expect(server.api.get("/health"), 200)
    finally:
        server.stop()
    print(f"\nScenario: {scenario}")
    for name, passed, detail in rows:
        print(f"[{'PASS' if passed else 'FAIL'}] {name} ({detail})")
    if missing:
        print("[N/A ] Not available yet, so left out of the mix: " + ", ".join(missing))
    (results / f"{scenario}-checks.json").write_text(json.dumps([list(row) for row in rows], indent=2) + "\n")
    return 0 if all(row[1] for row in rows) else 1


if __name__ == "__main__":
    sys.exit(main())
