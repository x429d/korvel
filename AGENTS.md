# Kolema — Laravel for Rust Application

This is a full-stack **Laravel for Rust** (`laravel-rust`) application with an **Inertia v3 + Vue 3 + TypeScript + Tailwind CSS v4 + Vite Plus** frontend, built-in **Reverb** WebSockets, **Redis** queues, and **TOTP Two-Factor Authentication**.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource (auth, settings, dashboard, websocket demo, queue test).
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests` and `RequireConfirmedPassword`).
- `src/models/` — Database models, policies, and factories (`User`, `Message`).
- `src/events/` — Broadcastable events (`MessageSentEvent`, `MessageDeletedEvent`).
- `src/jobs/` — Queued background jobs (`LogRequestJob`).
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands and scheduler.
- `database/migrations/` — Forward-only Rust SQL migrations.
- `resources/js/pages/` — Inertia Vue 3 page components.
- `resources/views/app.html` — Root MiniJinja HTML template.
- `tests/` — Feature and unit tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test`
- Run app commands: `cargo run -- <command>` (e.g. `cargo run -- route:list`, `cargo run -- migrate`, `cargo run -- reverb:start`, `cargo run -- queue:work`)
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first via `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`.
- Keep handlers lean and resource-oriented, write idiomatic Rust, and keep each model's factory and policy in the model's file (`src/models/`).
- Always test HTTP endpoints, auth, 2FA, broadcasting, and queued jobs under `tests/` using `#[laravel::test]`.
