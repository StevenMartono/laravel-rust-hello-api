use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn users_are_listed(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password"
    })
    .await?;

    app.get("/api/users").await.assert_ok().assert_json(json!({
        "data": [{ "name": "Taylor", "email": "taylor@example.com" }],
    }));

    Ok(())
}

#[laravel::test]
async fn a_user_can_be_created(app: Application) -> laravel::Result<()> {
    app.post("/api/users")
        .json(json!({
            "name": "Taylor",
            "email": "taylor@example.com",
            "password": "secret-password",
        }))
        .await
        .assert_created()
        .assert_json(json!({
            "data": { "name": "Taylor", "email": "taylor@example.com" },
        }))
        .assert_json_missing_path("data.password");

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_user_can_be_shown(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password"
    })
    .await?;

    app.get(format!("/api/users/{}", user.id))
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "id": user.id, "name": "Taylor" } }))
        .assert_json_missing_path("data.password")
        .assert_json_missing_path("data.remember_token");

    Ok(())
}

#[laravel::test]
async fn a_user_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password"
    })
    .await?;

    app.put(format!("/api/users/{}", user.id))
        .json(json!({ "name": "Taylor Updated" }))
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "id": user.id, "name": "Taylor Updated" } }))
        .assert_json_missing_path("data.password");

    app.assert_database_has("users", json!({ "id": user.id, "name": "Taylor Updated" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_user_keeps_its_email_when_updated_without_one(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password"
    })
    .await?;

    app.put(format!("/api/users/{}", user.id))
        .json(json!({ "name": "Taylor Updated" }))
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "email": "taylor@example.com" } }));

    Ok(())
}

#[laravel::test]
async fn a_user_can_be_deleted(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password"
    })
    .await?;

    app.delete(format!("/api/users/{}", user.id)).await.assert_no_content();

    app.assert_database_empty("users").await;

    Ok(())
}

#[laravel::test]
async fn creating_a_user_requires_valid_input(app: Application) {
    app.post("/api/users")
        .json(json!({ "name": "", "email": "not-an-email", "password": "" }))
        .await
        .assert_status(422)
        .assert_invalid(&["name", "email", "password"]);
}

#[laravel::test]
async fn creating_a_user_rejects_a_duplicate_email(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password"
    })
    .await?;

    app.post("/api/users")
        .json(json!({ "name": "Jess", "email": "taylor@example.com", "password": "secret-password" }))
        .await
        .assert_status(422)
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn updating_a_user_keeps_its_own_email_unique(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password"
    })
    .await?;

    app.put(format!("/api/users/{}", user.id))
        .json(json!({ "email": "taylor@example.com", "name": "Jess" }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn an_unknown_user_is_not_found(app: Application) {
    app.get("/api/users/999999")
        .await
        .assert_status(404)
        .assert_json(json!({ "message": "Not Found" }));
    app.put("/api/users/999999")
        .json(json!({ "name": "Nobody" }))
        .await
        .assert_not_found();
    app.delete("/api/users/999999").await.assert_not_found();
}

#[laravel::test]
async fn passwords_never_appear_in_responses(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password"
    })
    .await?;

    app.get("/api/users")
        .await
        .assert_json_missing_path("data.0.password")
        .assert_json_missing_path("data.0.remember_token");

    Ok(())
}
