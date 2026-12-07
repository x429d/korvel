# Kolema

A high-performance full-stack web application powered by **Laravel for Rust** (`laravel-rust`), **Inertia v3**, **Vue 3**, **Tailwind CSS v4**, and **Vite Plus** (Rolldown + Oxc).

## Key Features

- **Laravel for Rust (`laravel-rust` 0.2)** — Async Tokio/Axum runtime with `mimalloc`, typed ORM, forward-only SQL migrations, queues, and `#[laravel::test]` isolated feature tests
- **Inertia v3 + Vue 3.5 + SSR** — Built-in zero-Axios XHR client, `<Form>` components, TypeScript 5.9, and Node SSR bundle
- **Vite Plus (`vite-plus`)** — Powered by Rolldown and Oxc for sub-second builds, linting, and formatting
- **Built-in Reverb WebSockets** — Real-time private-channel messaging demo (`/websocket-demo`) with `@laravel/echo-vue`
- **Redis & Database Queues** — Background job processing (`/api/queue-test` + `LogRequestJob`)
- **Authentication & TOTP 2FA** — Registration, login, email verification, password reset, password confirmation, and TOTP two-factor authentication with QR codes and recovery codes

## Prerequisites

- **Rust** (1.99+) & **Cargo**
- **Node.js** (22.18+ / 24.11+ / 26+) & **npm**
- **Docker** (optional, for containerized MySQL, Redis, Mailpit, Reverb, and SSR)

## Quick Start

1. **Configure environment**
   ```bash
   cp .env.example .env
   cargo run -- key:generate
   ```

2. **Run database migrations**
   ```bash
   cargo run -- migrate
   ```

3. **Install frontend dependencies and start dev servers**
   ```bash
   npm install
   npm run dev
   ```
   This starts the Rust HTTP server, queue worker, Reverb WebSocket server, and Vite Plus dev server together.

## Verification & Testing

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
npm run types:check
npm run check
npm run build:ssr
```

## Docker

```bash
docker compose up -d --build
```

## License

MIT
