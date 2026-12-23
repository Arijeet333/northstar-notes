# Redis integration roadmap (server-side only)

This repository is intentionally frontend-only. A browser must not connect directly to Redis: Redis is not an HTTP application database, and embedding credentials in JavaScript/WASM would expose them to every visitor.

When a backend is added, keep the Leptos client unchanged and add a Rust API service (for example Axum) that authenticates users and owns all Redis access.

Suggested design:

- PostgreSQL (or another durable database) is the source of truth for notes.
- Redis is an optional cache for hot note lists, search suggestions, rate limits, and short-lived sessions.
- Cache keys should be namespaced by tenant/user, e.g. `notes:v1:user:{user_id}:list`.
- Invalidate a user's cached list after create/update/delete; use TTL as a safety net, not as the only consistency mechanism.
- Never accept a user ID from an unauthenticated client as authorization; derive identity from the authenticated session/token.
- Use TLS, private networking, ACL users, and environment-based secrets for Redis.

Possible future endpoints: `GET /api/notes`, `POST /api/notes`, `PATCH /api/notes/{id}`, `DELETE /api/notes/{id}`. The existing `note-core::Note` type is a starting shared model, not a complete API contract.
