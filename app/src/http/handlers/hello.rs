use laravel::inertia::{self, Page, props};
use laravel::model::{create};
use laravel::time::Timestamp;

use crate::models::BankAccount;
use crate::models::User;

pub async fn check() -> Page {
    let curnt_user: Result<User, _> = create!(User {
        // id: 3,
        name: "sasd 4",
        email: "123123123@asd.ss",
        email_verified_at: None,
        password: "123456",
        remember_token: None,
        created_at: Timestamp::now(),
        updated_at: Timestamp::now()
    }).await;

    let bank_account: Result<BankAccount, _> = create!(BankAccount {
        // id: 2,
        user_id: curnt_user.unwrap().id,
        title: "Bank Account #4".to_string(),
        body: None,
        balance: 990,
        published_at: None,
        created_at: Timestamp::now(),
        updated_at: Timestamp::now(),
    }).await;

    inertia::render("Hello", props! { welcomeText => bank_account.unwrap().title })
}
