use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;
use laravel::time::Timestamp;

#[middleware]
pub async fn require_confirmed_password(request: Request, next: Next) -> laravel::Result<Response> {
    let session = request.session()?;
    let confirmed_at = session.get::<Timestamp>("auth.password_confirmed_at");

    if let Some(confirmed_at) = confirmed_at
        && confirmed_at.plus(3.hours()) > laravel::now().timestamp()
    {
        return Ok(next.run(request).await);
    }

    if request.wants_json() {
        return Ok((
            StatusCode::LOCKED,
            Json(serde_json::json!({ "message": "Password confirmation required." })),
        )
            .into_response());
    }

    if request.method() == "GET" {
        session.put("url.intended", request.uri().to_string());
    }

    Ok(Redirect::to("/user/confirm-password").into_response())
}
