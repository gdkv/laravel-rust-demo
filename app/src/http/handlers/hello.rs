use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::time::Timestamp;

use crate::models::BankAccount;
use crate::models::User;

pub async fn check() -> Page {
    let curnt_user: Result<User, _> = create!(User {
        id: 1,
        name: "sasd",
        email: "index@asd.ss",
        email_verified_at: None,
        password: "123456",
        remember_token: None,
        created_at: Timestamp::now(),
        updated_at: Timestamp::now()
    }).await;

    let bank_account: Result<BankAccount, _> = create!(BankAccount {
        id: 1,
        user_id: curnt_user.unwrap().id,
        title: "Bank Account #1".to_string(),
        body: None,
        balance: 10012,
        published_at: None,
        created_at: Timestamp::now(),
        updated_at: Timestamp::now(),
    }).await;

    inertia::render("Hello", props! { welcomeText => bank_account.unwrap().title })
}
