use laravel::foundation::Inspiring;
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let inspiring = laravel::resolve::<Inspiring>().await?;
        let quote_raw = inspiring.quote();
        let (message, author) = quote_raw
            .rsplit_once(" - ")
            .map(|(m, a)| (m.trim(), a.trim()))
            .unwrap_or((quote_raw.trim(), ""));

        let sidebar_open = request.cookie("sidebar_state").as_deref() != Some("false");
        let status = request
            .session()
            .ok()
            .and_then(|session| session.get::<String>("status"));

        Ok(props! {
            name => laravel::config().app.name.clone(),
            quote => serde_json::json!({
                "message": message,
                "author": author,
            }),
            auth => serde_json::json!({
                "user": user,
            }),
            sidebarOpen => sidebar_open,
            if let Some(status) = status {
                status,
            }
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
