use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::User;

#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    pub email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DestroyProfile {
    #[validate(required, current_password)]
    pub password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    pub current_password: Password,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

pub async fn edit_profile() -> Page {
    inertia::render("settings/Profile", props! { "mustVerifyEmail" => true })
}

pub async fn update_profile(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let email_changed = user.email != form.email;
    let mut query = user.update().fill(&form);

    if email_changed {
        query = query.email_verified_at(None::<Timestamp>);
    }

    query.await?;

    Ok(redirect!(edit_profile))
}

pub async fn destroy_profile(
    auth: Auth<User>,
    inertia: Inertia,
    Authenticated(user): Authenticated<User>,
    Valid(_form): Valid<DestroyProfile>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    user.delete().await?;

    Ok(Redirect::to("/"))
}

pub async fn edit_password() -> Page {
    inertia::render("settings/Password", props! {})
}

pub async fn update_password(
    auth: Auth<User>,
    Valid(form): Valid<UpdatePassword>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Ok(Redirect::back())
}

pub async fn edit_appearance() -> Page {
    inertia::render("settings/Appearance", props! {})
}

pub async fn show_two_factor(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render(
        "settings/TwoFactor",
        props! {
            "twoFactorEnabled" => user.has_enabled_two_factor_authentication(),
            "requiresConfirmation" => true,
        },
    )
}
