# Testing work log

## 2026-12-29
- Wrote `api_check.py`, `security_check.py` and `failure_check.py` in `security-tests/`, with shared tools in `harness.py`.
- Wrote the k6 test in `load-tests/tasks.js`. `load-tests/run.py` adds the data, runs k6 and checks the data afterwards.
- Tested a private snapshot of the backend. It had teams, boards, links, invites and reports, but no refresh tokens or sessions.
- Changed test sign-in to the real two steps, reading codes from the development email log.
- Outages are made with small proxies. The shared containers were never stopped.
- Fixed two test mistakes: scripts running side by side used different passwords, and one check mistook a test string for a leak.
- The 1,000-user and login-burst scenarios are ready but were not run.
- Refresh and session tests are written but have never run, so they may need small corrections.
- Results: `docs/SECURITY_TEST.md` and `docs/STRESS_TEST.md`.
