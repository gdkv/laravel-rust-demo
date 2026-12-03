use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct BankAccount {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub body: Option<String>,

    pub balance: i64,

    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

