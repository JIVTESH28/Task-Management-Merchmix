// Load test for the task API. SCENARIO picks smoke, stress or login-burst. load-tests/run.py starts it.
import http from 'k6/http';
import { check, fail, sleep } from 'k6';
import { Counter, Rate, Trend } from 'k6/metrics';

const BASE = __ENV.BASE_URL;
const SCENARIO = __ENV.SCENARIO || 'smoke';
const PASSWORD = __ENV.USER_PASSWORD;
const STATUSES = ['todo', 'in_progress', 'in_review', 'done'];

const PLANS = {
  smoke: {
    users: 20,
    scenarios: { smoke: { executor: 'constant-vus', vus: 20, duration: '10s', exec: 'useApp' } },
  },
  stress: {
    users: 1000,
    scenarios: {
      stress: {
        executor: 'ramping-vus', exec: 'useApp', startVUs: 0, gracefulStop: '30s',
        stages: [
          { duration: '40s', target: 1000 },
          { duration: '2m', target: 1000 },
          { duration: '10s', target: 0 },
        ],
      },
    },
  },
  'login-burst': {
    users: 50,
    scenarios: {
      readers: { executor: 'constant-vus', vus: 50, duration: '30s', exec: 'useApp' },
      logins: { executor: 'per-vu-iterations', vus: 500, iterations: 1, startTime: '8s', maxDuration: '40s', exec: 'signIn' },
    },
  },
};
const plan = PLANS[SCENARIO];
let logged = 0;
let session = null;

const errors = new Rate('request_errors');
const viewTime = new Trend('view_my_tasks_ms', true);
const loginTime = new Trend('login_ms', true);
const wrongData = new Counter('wrong_data');
const loginRefused = new Counter('login_refused');
const cacheHits = new Rate('cache_hits');

export const options = {
  scenarios: plan.scenarios,
  setupTimeout: '3m',
  summaryTrendStats: ['avg', 'med', 'p(95)', 'p(99)', 'max'],
  thresholds: {
    request_errors: ['rate<0.01'],
    view_my_tasks_ms: ['p(95)<500'],
    wrong_data: ['count==0'],
  },
};

/** Returns the email of the numbered load test user, starting at 1. */
function emailOf(number) {
  return `load${String(number).padStart(4, '0')}@loadtest.local`;
}

/** Returns request settings with the token and a metric name. */
function settings(token, name) {
  return { headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' }, tags: { name }, timeout: '30s' };
}

/** Returns the refresh token set by a reply, or null. */
function refreshCookie(reply) {
  const cookie = reply.cookies.taskapp_refresh;
  return cookie ? cookie[0].value : null;
}

/** Signs in every user in small groups. Returns the tokens and which planning routes exist. */
export function setup() {
  const paths = http.get(`${BASE}/api-docs/openapi.json`).json('paths');
  const tokens = [];
  for (let first = 1; first <= plan.users; first += 10) {
    const group = [];
    for (let number = first; number < first + 10 && number <= plan.users; number += 1) {
      const body = JSON.stringify({ email: emailOf(number), password: PASSWORD });
      group.push(['POST', `${BASE}/auth/login`, body, { headers: { 'Content-Type': 'application/json' } }]);
    }
    const challenges = http.batch(group).map((reply) => {
      if (reply.status !== 200) fail(`login in setup gave ${reply.status}: ${reply.body}`);
      return reply.json('login_challenge_id');
    });
    const mails = http.batch(challenges.map((_, index) => ['GET', `${BASE}/dev/email-logs/latest?email=${emailOf(first + index)}`]));
    const verified = http.batch(challenges.map((id, index) => ['POST', `${BASE}/auth/verify-2fa`,
      JSON.stringify({ login_challenge_id: id, code: mails[index].json('code') }), { headers: { 'Content-Type': 'application/json' } }]));
    for (const reply of verified) {
      if (reply.status !== 200) fail(`code step in setup gave ${reply.status}: ${reply.body}`);
      tokens.push({ access: reply.json('access_token'), refresh: refreshCookie(reply) });
    }
    sleep(0.2);
  }
  return {
    tokens,
    refresh: '/auth/refresh' in paths && SCENARIO !== 'login-burst',
    boards: '/boards/{id}/tasks' in paths,
    move: '/tasks/{id}/move' in paths,
    reports: '/reports/progress' in paths,
  };
}

/** Records whether the reply has the wanted status. */
function ok(reply, status, name) {
  const good = check(reply, { [`${name} gives ${status}`]: (r) => r.status === status });
  errors.add(!good);
  return good;
}

/** Counts data that breaks a rule and logs the first three for each virtual user. */
function wrong(message) {
  wrongData.add(1);
  logged += 1;
  if (logged <= 3) console.error(message);
}

/** Reads the user's list, checks that it is theirs and complete, and returns the tasks. */
function viewMyTasks(token, email) {
  const reply = http.get(`${BASE}/tasks/view-my-tasks`, settings(token, 'view-my-tasks'));
  viewTime.add(reply.timings.duration);
  if (!ok(reply, 200, 'view-my-tasks')) return null;
  const body = reply.json();
  cacheHits.add(body.cache.hit);
  if (body.user.email !== email || body.tasks.length !== 8 || body.tasks.some((task) => task.assigned_to !== email)) {
    wrong(`${email} got a wrong list: ${body.user.email}, ${body.tasks.length} tasks`);
  }
  return body.tasks;
}

/** Changes the status of one task and checks that the next read shows it. */
function moveTask(data, token, email, tasks) {
  const task = tasks[Math.floor(Math.random() * tasks.length)];
  const choices = data.move ? STATUSES : ['todo', 'in_progress', 'done'];
  const status = choices[Math.floor(Math.random() * choices.length)];
  const body = JSON.stringify({ status });
  const reply = data.move
    ? http.post(`${BASE}/tasks/${task.id}/move`, body, settings(token, 'move'))
    : http.patch(`${BASE}/tasks/${task.id}`, body, settings(token, 'edit-status'));
  if (!ok(reply, 200, 'move')) return;
  const seen = (viewMyTasks(token, email) || []).find((row) => row.id === task.id);
  if (seen && seen.status !== status) wrong(`${email} moved a task to ${status} but then read ${seen.status}`);
}

/** Replaces the user's tokens, as the browser does when the access token runs out. */
function refreshSession() {
  const reply = http.post(`${BASE}/auth/refresh`, null, { headers: { Cookie: `taskapp_refresh=${session.refresh}` }, tags: { name: 'refresh' }, timeout: '30s' });
  if (ok(reply, 200, 'refresh')) session = { access: reply.json('access_token'), refresh: refreshCookie(reply) };
}

/** One round of a user's work: read the list, sometimes do one other thing, then pause. */
export function useApp(data) {
  const number = ((__VU - 1) % data.tokens.length) + 1;
  session = session || data.tokens[number - 1];
  const token = session.access;
  const email = emailOf(number);
  const tasks = viewMyTasks(token, email);
  const dice = Math.random();
  if (tasks && dice < 0.12) {
    moveTask(data, token, email, tasks);
  } else if (dice < 0.27 && data.boards) {
    const board = `00000000-0000-0000-0001-${String(((number - 1) % 20) + 1).padStart(12, '0')}`;
    const reply = http.get(`${BASE}/boards/${board}/tasks`, settings(token, 'board'));
    if (ok(reply, 200, 'board') && reply.json('tasks').some((task) => task.assigned_to !== email)) wrong(`${email} saw another person's task`);
  } else if (dice < 0.42) {
    ok(http.get(`${BASE}/notifications`, settings(token, 'notifications')), 200, 'notifications');
  } else if (dice < 0.47 && data.reports) {
    ok(http.get(`${BASE}/reports/progress`, settings(token, 'report')), 200, 'report');
  } else if (dice < 0.49 && data.refresh) {
    refreshSession();
  }
  sleep(1 + Math.random());
}

/** Sends the password step once. A clean 429 or 503 counts as refused, not as an error. */
export function signIn() {
  const number = 501 + ((__VU - 1) % 500);
  const body = JSON.stringify({ email: emailOf(number), password: PASSWORD });
  const reply = http.post(`${BASE}/auth/login`, body, { headers: { 'Content-Type': 'application/json' }, tags: { name: 'login' }, timeout: '35s' });
  loginTime.add(reply.timings.duration);
  if (reply.status === 429 || reply.status === 503) loginRefused.add(1);
  else ok(reply, 200, 'login');
}
