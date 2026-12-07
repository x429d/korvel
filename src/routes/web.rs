use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    auth, dashboard, passwords, settings, two_factor, verification, websocket_demo, welcome,
};
use crate::http::middleware::require_confirmed_password;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);

        route.get("/register", auth::show_register);
        route.post("/register", auth::register);

        route.get("/forgot-password", passwords::show_forgot_password);
        route.post("/forgot-password", passwords::send_reset_link);

        route.get("/reset-password/{token}", passwords::show_reset_password);
        route.post("/reset-password", passwords::reset_password);

        route.get("/two-factor-challenge", two_factor::show_challenge);
        route.post("/two-factor-challenge", two_factor::store_challenge);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);

        route.get("/verify-email", verification::notice);
        route
            .get("/verify-email/{id}/{hash}", verification::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
        route
            .post("/email/verification-notification", verification::resend)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));

        route.get("/user/confirm-password", auth::show_confirm_password);
        route.post("/user/confirm-password", auth::confirm_password);

        route.get("/settings", async || Redirect::to("/settings/profile"));
        route.get("/settings/profile", settings::edit_profile);
        route.patch("/settings/profile", settings::update_profile);
        route.delete("/settings/profile", settings::destroy_profile);

        route.get("/settings/password", settings::edit_password);
        route
            .put("/settings/password", settings::update_password)
            .middleware(Throttle::per_minute(6).bucket("password-update"));

        route.get("/settings/appearance", settings::edit_appearance);

        route
            .get("/settings/two-factor", settings::show_two_factor)
            .middleware(require_confirmed_password);

        route
            .prefix("/user")
            .middleware(require_confirmed_password)
            .group(|route| {
                route.post("/two-factor-authentication", two_factor::enable);
                route.delete("/two-factor-authentication", two_factor::disable);
                route.post(
                    "/confirmed-two-factor-authentication",
                    two_factor::confirm,
                );
                route.get("/two-factor-qr-code", two_factor::qr_code);
                route.get("/two-factor-secret-key", two_factor::secret_key);
                route.get("/two-factor-recovery-codes", two_factor::recovery_codes);
                route.post(
                    "/two-factor-recovery-codes",
                    two_factor::regenerate_recovery_codes,
                );
            });
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", dashboard::show);
            route.get("/websocket-demo", websocket_demo::index);
            route.post("/api/websocket/send", websocket_demo::store);
            route.delete("/api/websocket/message/{message}", websocket_demo::destroy);
        });

    route.fallback(async || laravel::abort(404));
}
