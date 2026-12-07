use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Message {
    pub id: i64,
    pub user_id: i64,
    pub message: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct MessagePolicy;

#[policy]
impl MessagePolicy {
    pub fn delete(user: &User, message: &Message) -> bool {
        user.id == message.user_id
    }
}

#[factory(Message)]
pub struct MessageFactory;

impl MessageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Message> {
        create!(Message {
            user: User::factory(),
            message: fake.sentence(),
        })
    }
}
