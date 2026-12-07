use app::events::{MessageDeletedEvent, MessageSentEvent};
use app::models::{Message, User};
use laravel::broadcast;
use laravel::testing::prelude::*;

#[laravel::test]
async fn websocket_demo_page_requires_auth_and_displays_messages(
    app: Application,
) -> laravel::Result<()> {
    app.get("/websocket-demo")
        .await
        .assert_redirect_to("/login");

    let user = User::factory().create().await?;
    Message::factory().count(3).create().await?;

    app.get("/websocket-demo")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("WebSocketDemo")
        .has_count("initialMessages", 3)
        .equals("currentUser.id", user.id)
        .equals("currentUser.name", user.name.as_str());

    Ok(())
}

#[laravel::test]
async fn sending_a_message_persists_it_and_broadcasts_event(
    app: Application,
) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();
    let user = User::factory().create().await?;

    app.post("/api/websocket/send")
        .acting_as(&user)
        .form([("message", "Test message")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "messages",
        json!({
            "message": "Test message",
            "user_id": user.id,
        }),
    )
    .await;

    broadcasts.assert_broadcasted_where::<MessageSentEvent>(|event| {
        event.channels == ["private-demo"]
            && event.payload["message"] == "Test message"
            && event.payload["userId"] == user.id
            && event.payload["user"] == user.name
    });

    Ok(())
}

#[laravel::test]
async fn sending_a_message_validates_required_and_max_length(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/websocket/send")
        .acting_as(&user)
        .form([("message", "")])
        .await
        .assert_invalid(&["message"]);

    let too_long = "a".repeat(501);
    app.post("/api/websocket/send")
        .acting_as(&user)
        .form([("message", too_long.as_str())])
        .await
        .assert_invalid(&["message"]);

    Ok(())
}

#[laravel::test]
async fn user_can_delete_own_message_but_not_another_users_message(
    app: Application,
) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();
    let user = User::factory().create().await?;
    let other_user = User::factory().create().await?;

    let own_message = Message::factory()
        .for_(Message::user, &user)
        .create()
        .await?;
    let other_message = Message::factory()
        .for_(Message::user, &other_user)
        .create()
        .await?;

    app.delete(format!("/api/websocket/message/{}", other_message.id))
        .acting_as(&user)
        .await
        .assert_forbidden();

    app.assert_model_exists(&other_message).await;

    app.delete(format!("/api/websocket/message/{}", own_message.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    app.assert_model_missing(&own_message).await;

    broadcasts.assert_broadcasted_where::<MessageDeletedEvent>(|event| {
        event.channels == ["private-demo"] && event.payload["messageId"] == own_message.id
    });

    Ok(())
}

fn app_with_reverb() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "test-app"),
            ("REVERB_APP_KEY", "test-key"),
            ("REVERB_APP_SECRET", "test-secret"),
        ])
        .create()
}

#[laravel::test(app = app_with_reverb)]
async fn broadcasting_auth_authorizes_demo_channel_for_authenticated_users(
    app: Application,
) -> laravel::Result<()> {
    app.post("/broadcasting/auth")
        .form([("socket_id", "123.456"), ("channel_name", "private-demo")])
        .await
        .assert_forbidden();

    let user = User::factory().create().await?;

    app.post("/broadcasting/auth")
        .acting_as(&user)
        .form([("socket_id", "123.456"), ("channel_name", "private-demo")])
        .await
        .assert_ok()
        .assert_json_matches(|json| json.has("auth").etc());

    Ok(())
}
