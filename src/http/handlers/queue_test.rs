use laravel::prelude::*;
use serde_json::{Map, Value, json};

use crate::jobs::LogRequestJob;

pub async fn dispatch(request: Request) -> laravel::Result<Json<Value>> {
    let payload = extract_payload(&request);

    let request_data = json!({
        "method": request.method().as_str(),
        "url": request.full_url(),
        "ip": request.ip().to_string(),
        "user_agent": request.header("user-agent"),
        "payload": payload,
    });

    LogRequestJob {
        request_data: request_data.clone(),
    }
    .dispatch()
    .delay(1.seconds())
    .await?;

    Ok(Json(json!({
        "message": "Job dispatched successfully",
        "data": request_data,
        "queued_at": laravel::now().format("%Y-%m-%d %H:%M:%S"),
    })))
}

fn extract_payload(request: &Request) -> Value {
    if let Ok(json_body) = request.json::<Value>()
        && !json_body.is_null()
    {
        return json_body;
    }

    if let Some(query) = request.uri().query() {
        let mut map = Map::new();
        for pair in query.split('&').filter(|s| !s.is_empty()) {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            map.insert(k.to_owned(), Value::String(v.to_owned()));
        }
        return Value::Object(map);
    }

    json!({})
}
