# Skill: Security Audit

Trigger: code touching authentication, authorization, user input, file uploads, payments, secrets or external APIs; before a release; or on user request.

## Hard Rules

- Report findings first. Fix nothing without user approval, except a secret about to be committed: stop and warn immediately.
- Every fix follows the TDD workflow: a failing test proves the vulnerability, then the fix makes it pass.
- Never print, log or copy a real secret in your output. Refer to it by file and line.
- Prefer the framework's built-in protection over custom code (CSRF middleware, ORM bindings, template auto-escaping, Policies/Guards).

## 1. Secrets

- Search tracked files for keys, tokens, passwords and private keys: `git grep -nIE '(api[_-]?key|secret|token|passw(or)?d|BEGIN [A-Z ]*PRIVATE KEY)'`.
- Check `.env*`, config files, fixtures, test data, CI files and Docker files.
- Verify `.gitignore` covers `.env`, credentials and local settings.
- A secret ever committed is compromised: it must be rotated, not just deleted. Say so.
- Secrets come from environment variables or a secret manager, never from source code.

## 2. Input Validation & Injection

| Threat | Check | Required fix |
|---|---|---|
| SQL injection | String concatenation or interpolation in queries, raw query helpers | Parameterized queries / ORM bindings; whitelist for dynamic column or sort names |
| XSS | Unescaped output (`{!! !!}`, `v-html`, `dangerouslySetInnerHTML`, `innerHTML`, `|safe`) | Auto-escaping; sanitize HTML with a vetted library when rich text is required |
| CSRF | State-changing routes without CSRF protection; GET routes that mutate | Framework CSRF middleware; `SameSite` cookies; mutations only on POST/PUT/PATCH/DELETE |
| Command injection | User data passed to a shell | Argument arrays without a shell; whitelist values |
| Path traversal | User data in file paths | Canonicalize and confine to a base directory; generated file names |
| Mass assignment | Whole request bodies passed to models | Explicit allowed fields (`$fillable`, DTOs, FormRequest `validated()`) |
| SSRF | User-supplied URLs fetched by the server | Allowlist hosts; block private IP ranges |
| Code / template injection | `eval`, dynamic templates, unsafe deserialization of input | Remove; parse data-only formats with a schema |
| Header / log injection | Input with line breaks in headers, mails or logs | Reject control characters; structured logging |
| Open redirect | Redirect target taken from the request | Relative paths or an allowlist |
| Prompt injection | Untrusted text reaching an LLM that has tools or secrets | Least-privilege tools, authorization per call, human approval for irreversible actions |

Validate every input at the boundary (FormRequest, DTO, schema validator): type, length, format, range. Reject by default.

## 3. Access Control

- Every route or handler that reads or changes a resource checks **authentication** and **authorization** (Policies, Guards, middleware), not only the UI.
- **IDOR**: an ID from the request (`/orders/{id}`) must be checked against the current user's ownership or role. Scope queries by owner (`$user->orders()->findOrFail($id)`), never `Order::find($id)` alone.
- Admin and internal endpoints are protected server-side.
- Deny by default: a new route without an explicit rule is a finding.

## 4. Other Checks

- Passwords hashed with bcrypt / argon2 via the framework. Never custom crypto.
- Sessions and tokens: expiry, rotation on login, `HttpOnly` + `Secure` cookies.
- Rate limiting on login, password reset and expensive endpoints.
- Error responses leak no stack traces, SQL or internal paths in production.
- Dependencies: run the ecosystem audit (`cargo audit`, `npm audit`, `composer audit`, `pip-audit`, `govulncheck`).

## Output

```text
[CRITICAL|HIGH|MEDIUM|LOW] file:line - vulnerability
  Impact: what an attacker can do
  Fix: concrete change
```

Sort by severity. End with the list of checks that passed, so the user knows what was covered.
