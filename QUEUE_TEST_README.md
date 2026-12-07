# Queue Test API

## Описание

API endpoint для тестирования фоновых очередей на **Laravel for Rust** (`laravel-rust`).

## Компоненты

### 1. Job: `LogRequestJob`
- **Расположение**: `src/jobs/mod.rs`
- **Функция**: Логирует данные запроса через `tracing::info!`
- **Данные**: Сохраняет метод, URL, IP, user agent и payload запроса

### 2. Handler: `queue_test::dispatch`
- **Расположение**: `src/http/handlers/queue_test.rs`
- **Функция**: Отправляет `LogRequestJob` в очередь с задержкой в 1 секунду (`1.seconds()`)

### 3. Route
- **Endpoint**: `GET /api/queue-test` и `POST /api/queue-test`
- **Регистрация**: `src/routes/api.rs`

## Использование

### 1. Запустить queue worker

```bash
cargo run -- queue:work
```

### 2. Отправить тестовый запрос

```bash
curl -X POST http://localhost:8000/api/queue-test \
  -H "Content-Type: application/json" \
  -d '{"test_key": "test_value", "number": 123}'
```

## Тестирование

```bash
cargo test queue_test
```
