use laravel::hash::Password;
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde_json::{Value, json};

use crate::models::User;

#[laravel::input(fills = User)]
#[validate(anyone)]
pub struct StoreUser {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, password)]
    pub password: Password,
}

#[laravel::input(fills = User)]
#[validate(anyone)]
pub struct UpdateUser {
    #[validate(max_length(255))]
    pub name: Sometimes<String>,
    #[validate(email, max_length(255), unique(User::email, ignore = route::<User>("user")))]
    pub email: Sometimes<String>,
    #[validate(password)]
    pub password: Sometimes<Password>,
}

pub async fn index() -> laravel::Result<Json<Value>> {
    let users = User::all().await?;

    Ok(Json(json!({ "data": users })))
}

pub async fn show(user: User) -> Json<Value> {
    Json(json!({ "data": user }))
}

pub async fn store(Valid(input): Valid<StoreUser>) -> laravel::Result<Created<Value>> {
    let user = create!(User { ..input }).await?;

    Ok(Created(json!({ "data": user })))
}

pub async fn update(mut user: User, Valid(input): Valid<UpdateUser>) -> laravel::Result<Json<Value>> {
    update!(user { ..input }).await?;

    Ok(Json(json!({ "data": user })))
}

pub async fn destroy(user: User) -> laravel::Result<NoContent> {
    user.delete().await?;

    Ok(NoContent)
}
