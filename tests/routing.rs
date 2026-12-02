use laravel::testing::prelude::*;

#[laravel::test]
async fn the_root_answers_with_json(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_json(json!({ "message": "hello from laravel rust" }));
}

#[laravel::test]
async fn unmatched_web_paths_are_not_found(app: Application) {
    app.get("/test").await.assert_not_found();
}

#[laravel::test]
async fn unmatched_api_paths_are_not_found(app: Application) {
    app.get("/api/nope").await.assert_not_found();
}
