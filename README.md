# Korvel

<p align="center">
  <strong>Full-stack web application powered by Laravel for Rust, Inertia v3, Vue 3, Tailwind CSS v4, and Vite Plus.</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Laravel_for_Rust-0.2-FF2D20?style=flat-square&logo=laravel&logoColor=white" alt="Laravel for Rust 0.2" />
  <img src="https://img.shields.io/badge/Rust-2024_Edition-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust 2024" />
  <img src="https://img.shields.io/badge/Inertia.js-v3.11-9553E9?style=flat-square" alt="Inertia v3" />
  <img src="https://img.shields.io/badge/Vue-3.5-4FC08D?style=flat-square&logo=vuedotjs&logoColor=white" alt="Vue 3.5" />
  <img src="https://img.shields.io/badge/Tailwind_CSS-v4.3-06B6D4?style=flat-square&logo=tailwindcss&logoColor=white" alt="Tailwind CSS v4" />
  <img src="https://img.shields.io/badge/Vite_Plus-Rolldown_+_Oxc-646CFF?style=flat-square&logo=vite&logoColor=white" alt="Vite Plus" />
</p>

---

## ✨ Highlights

- **⚡ Native Rust Backend (`laravel-rust` 0.2)** — Async Tokio/Axum runtime with `mimalloc` allocator, compile-time typed ORM queries, forward-only SQL migrations, and single-binary deployment.
- **🚀 Inertia v3 + Vue 3.5 + SSR** — Built-in lightweight XHR client (no Axios), `<Form>` components, TypeScript 5.9, Reka UI, and Node SSR rendering.
- **🦀 Vite Plus (`vite-plus`)** — Unified toolchain powered by **Rolldown** & **Oxc** for sub-second production/SSR builds, linting (`oxlint`), and formatting (`oxfmt`).
- **📡 Real-time WebSockets (Reverb)** — Built-in Rust Reverb server (`/websocket-demo`) with private channel authorization (`private-demo`), persistent messages, and `@laravel/echo-vue`.
- **🧵 Background Queues** — Async Redis & database job processing with delayed dispatch (`/api/queue-test` → `LogRequestJob`).
- **🔐 Auth & TOTP Two-Factor** — Registration, login with rate limiting, email verification, password reset, password confirmation, and TOTP 2FA with SVG QR codes & recovery codes.

---

## 🧱 Tech Stack

| Layer | Technology |
| --- | --- |
| **Backend Framework** | `laravel-rust` 0.2 (Tokio, Axum, SQLx, `mimalloc`) |
| **Databases** | SQLite (default local & isolated tests), MySQL 8.4, PostgreSQL |
| **Cache / Sessions / Queue** | Redis / Database / In-Memory |
| **WebSockets** | Built-in Rust Reverb + `@laravel/echo-vue` + `pusher-js` |
| **Frontend** | Inertia v3 (`@inertiajs/vue3`), Vue 3.5, TypeScript 5.9, Reka UI |
| **Styling** | Tailwind CSS v4.3, `tw-animate-css`, Lucide icons |
| **Bundler & Linter** | Vite Plus 1.9 (`vite` 8.4 / Rolldown + Oxc) |
| **Testing** | `#[laravel::test]` isolated database feature & job tests |

---

## 📂 Project Structure

```text
├── src/
│   ├── app.rs                  # Application::configure() — auth, routing, middleware, migrations
│   ├── main.rs                 # Binary entrypoint with mimalloc global allocator
│   ├── testing.rs              # Isolated test environment (in-memory SQLite + refresh_database)
│   ├── config/                 # Database, CORS, and service configuration sections
│   ├── console/                # CLI commands and task scheduler
│   ├── events/                 # Broadcastable events (MessageSentEvent, MessageDeletedEvent)
│   ├── jobs/                   # Queued background jobs (LogRequestJob)
│   ├── models/                 # Models, policies, and factories (User, Message)
│   ├── http/
│   │   ├── handlers/           # Resource-oriented handlers (auth, settings, 2FA, WebSocket, queue)
│   │   └── middleware/         # Appearance, Inertia shared props, password confirmation
│   └── routes/                 # web.rs, api.rs, channels.rs
├── database/
│   ├── migrations/             # Forward-only Rust SQL migrations
│   └── seeders/                # Database seeders
├── resources/
│   ├── css/app.css             # Tailwind CSS v4 theme & tokens
│   ├── views/app.html          # MiniJinja root template with Inertia & Vite tags
│   └── js/                     # Vue 3 pages, layouts, UI components, typed route helpers
├── tests/                      # Rust integration, feature, and job tests
├── Dockerfile                  # Multi-stage production build (Node SSR + Rust release binary)
└── compose.yaml                # App, queue worker, Reverb, SSR, MySQL 8.4, Redis 7, Mailpit
```

---

## 🚀 Quick Start

### Prerequisites

- **Rust** `1.99+` & Cargo
- **Node.js** `22.18+` / `24.11+` / `26+` & npm
- **Redis** (optional locally — switch `CACHE_STORE` / `QUEUE_CONNECTION` to `database` or `memory` in `.env` if running without Redis)

### Local Setup

1. **Configure environment and generate an app key**
   ```bash
   cp .env.example .env
   cargo run -- key:generate
   ```

2. **Run database migrations**
   ```bash
   cargo run -- migrate
   ```

3. **Install frontend dependencies and launch dev servers**
   ```bash
   npm install
   npm run dev
   ```
   `npm run dev` starts the Rust HTTP server (`:8000`), queue worker, Reverb WebSocket server (`:8080`), and Vite Plus dev server (`:5173`) concurrently.

---

## 🔌 Key Endpoints

| Endpoint | Purpose |
| --- | --- |
| `GET /` | Welcome page (`Welcome.vue`) |
| `GET /dashboard` | Authenticated + verified dashboard |
| `GET /websocket-demo` | Real-time Reverb chat demo (`private-demo` channel) |
| `POST /api/websocket/send` | Validate, persist, and broadcast `MessageSentEvent` |
| `DELETE /api/websocket/message/{id}` | Authorize owner, delete, and broadcast `MessageDeletedEvent` |
| `GET \| POST /api/queue-test` | Dispatch delayed `LogRequestJob` (`1s`) — see [QUEUE_TEST_README.md](QUEUE_TEST_README.md) |
| `GET /settings/*` | Profile, password, appearance, and TOTP 2FA management |
| `GET /up` | Built-in health check |

---

## 🧪 Testing & Quality Checks

```bash
# Rust tests (isolated SQLite per test with automatic rollback)
cargo test

# Rust linter & formatter
cargo clippy --all-targets -- -D warnings
cargo fmt --check

# Frontend TypeScript check, lint & format (Oxlint + Oxfmt)
npm run types:check
npm run check

# Production client & SSR build
npm run build:ssr
```

---

## 🐳 Docker Deployment

Run the full containerized stack (**App + Queue Worker + Reverb + Inertia SSR + MySQL 8.4 + Redis 7 + Mailpit**):

```bash
docker compose up -d --build
```

Run migrations inside the container:

```bash
docker compose exec app korvel migrate --force
```

---

## 📄 License

Open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
