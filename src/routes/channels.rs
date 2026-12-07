use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::User;

pub fn routes(channel: &mut Channels) {
    channel.private(
        "App.Models.User.{id}",
        async |Params(id): Params<i64>, user: Authenticated<User>| user.id == id,
    );

    channel.private("demo", async |_user: Authenticated<User>| true);
}
