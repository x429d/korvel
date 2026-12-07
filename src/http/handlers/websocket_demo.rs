use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::events::{MessageDeletedEvent, MessageSentEvent};
use crate::models::{Message, MessagePolicy, User};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ChatMessage {
    id: i64,
    message: String,
    user: String,
    user_id: i64,
    timestamp: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreMessage {
    #[validate(required, max_length(500))]
    pub message: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let mut messages = Message::query()
        .with(Message::user)
        .order_by(Message::created_at.desc())
        .order_by(Message::id.desc())
        .limit(50)
        .get()
        .await?;

    messages.reverse();

    let initial_messages: Vec<ChatMessage> = messages
        .into_iter()
        .map(|msg| ChatMessage {
            id: msg.id,
            message: msg.message,
            user: msg.user.name.clone(),
            user_id: msg.user_id,
            timestamp: msg.created_at.to_string(),
        })
        .collect();

    Ok(inertia::render(
        "WebSocketDemo",
        props! {
            "initialMessages" => initial_messages,
            "currentUser" => json!({
                "id": user.id,
                "name": user.name,
            }),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreMessage>,
) -> laravel::Result<Redirect> {
    let mut message = create!(Message {
        message: &form.message,
        user: &user,
    })
    .await?;

    message.load(Message::user).await?;

    MessageSentEvent {
        id: message.id,
        message: message.message,
        user: message.user.name.clone(),
        user_id: message.user_id,
        timestamp: message.created_at.to_string(),
    }
    .dispatch()
    .await?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    message: Message,
) -> laravel::Result<Redirect> {
    user.authorize(MessagePolicy::delete, &message).await?;

    let message_id = message.id;
    message.delete().await?;

    MessageDeletedEvent { message_id }.dispatch().await?;

    Ok(Redirect::back())
}
