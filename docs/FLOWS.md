# How sign-in and daily work flow

## In one minute

- **Admins** plan: they create teams, boards and tasks, invite people and see all progress.
- **Staff** do: they see only tasks assigned to them, and move those tasks along.
- The API checks the role on every request. Hiding a button in the UI is never the protection.
- New people join through a single-use invite link and choose their own password.
- **Two-factor sign-in is always on.** Login never returns a token. Only a correct code does.

## Signing in

```mermaid
sequenceDiagram
  participant U as Browser
  participant A as API
  participant D as Database
  U->>A: Email and password
  A->>D: Check password, save challenge
  A-->>U: Challenge ID only, no token
  Note over U,A: 6-digit code goes out by email
  U->>A: Challenge ID and code
  A->>D: Use up the challenge, start a session
  A-->>U: Access token, plus refresh token in a secure cookie
  U->>A: Requests with the access token
```

- A wrong email and a wrong password give the same message.
- Too many failed tries give a 429 with the wait time.
- Admins land on All tasks. Staff land on My tasks.

## Staying signed in

```mermaid
flowchart TD
  A[Access token expires after 15 minutes] --> B[Browser asks for a new one]
  B --> C{Refresh token}
  C -- Valid --> D[New access token and new refresh token]
  C -- Expired or signed out --> E[Back to sign in, with the reason]
  C -- Old one used again --> F[Possible theft: session ended]
  F --> E
```

- Reloading the page works the same way, because the access token is kept only in memory.
- After 7 days a full sign-in is needed again.

## Joining the team

```mermaid
flowchart LR
  A[Admin sends name, email, role, teams] --> B[API returns a link once]
  B --> C[Admin shares the link]
  C --> D[New person sets a password]
  D --> E{Link valid and unused?}
  E -- Yes --> F[Account created, added to teams]
  E -- No --> G[Clear message: ask for a new link]
  F --> H[Sign in]
```

## Moving work along

```mermaid
flowchart LR
  A[Admin creates a task] --> B[Admin assigns it]
  B --> C[Staff gets a notification]
  C --> D[To do]
  D --> E[In progress]
  E --> F[In review]
  F --> G[Done]
  G -.-> E
```

- Dragging a card shows the new place at once. If the API refuses, the card goes back and a pop-up says why.
- Every change clears the cached task list of the people affected.
- Reaching "Done" records the finish time, which feeds the charts.

## Who can do what

| Action | Admin | Staff |
|---|---|---|
| Create, edit, assign, link or delete tasks | ✅ | ❌ |
| Move a task or change its status | ✅ Any | Own tasks only |
| See boards | ✅ All | Own teams, own tasks only |
| See charts | ✅ Everyone | Own numbers only |
| Create teams and boards, invite people | ✅ | ❌ |

Someone else's task gives staff a 404, not a 403. That way nobody can learn which task IDs exist.

## Screens

| Screen | Admin | Staff |
|---|---|---|
| Sign in, accept invite | ✅ | ✅ |
| My tasks | ✅ | ✅ |
| All tasks (table) | ✅ | ❌ |
| Board (kanban or table) | ✅ | ✅ |
| Task details: dates, subtasks, links | ✅ Edit | Read, change status |
| Progress charts | ✅ | ✅ |
| Teams and people | ✅ | ❌ |

## Attacks we test for

| Attack | Protection |
|---|---|
| SQL injection | Every value is a bound parameter |
| Script injection | React escapes text, the API returns JSON only |
| Huge passwords or bodies | Size limits are checked before hashing |
| Password guessing | 10 failed tries per email and address in 5 minutes |
| Stealing a refresh token | Scripts cannot read the cookie, and reuse ends the session |
| Changing the role in a token | The signature check fails |
| Sending `role` or `created_by_id` in a request | Identity comes from the token only |
| Guessing another person's task ID | 404 |

Results go in `SECURITY_TEST.md` and `STRESS_TEST.md` once the tests have run.
