use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::queue_test;

pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        Json(json!({ "laravel": laravel::VERSION }))
    });
    route.get("/queue-test", queue_test::dispatch);
    route.post("/queue-test", queue_test::dispatch);
}
