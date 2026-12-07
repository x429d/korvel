use laravel::event::Event;

#[derive(Event, Clone, Debug)]
#[event(broadcast(private = "demo"))]
pub struct MessageSentEvent {
    pub id: i64,
    pub message: String,
    pub user: String,
    #[event(rename = "userId")]
    pub user_id: i64,
    pub timestamp: String,
}

#[derive(Event, Clone, Debug)]
#[event(broadcast(private = "demo"))]
pub struct MessageDeletedEvent {
    #[event(rename = "messageId")]
    pub message_id: i64,
}
