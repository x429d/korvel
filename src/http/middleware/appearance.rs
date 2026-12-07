use laravel::http::{Next, Request, Response, middleware};

#[middleware]
pub async fn handle_appearance(request: Request, next: Next) -> Response {
    let appearance = request
        .cookie("appearance")
        .filter(|value| matches!(value.as_str(), "light" | "dark" | "system"))
        .unwrap_or_else(|| "system".to_owned());

    laravel::view::share("appearance", appearance);

    next.run(request).await
}
