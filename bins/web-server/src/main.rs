use std::{sync::Arc, time::Duration};

use adapters::ApiState;
use application::{services::UserService, usecases::UserRegistrationUseCase};
use infrastructure::etc::Argon2Hasher;
use infrastructure::persistence::postgres::UserRepoPG;
use shared::config::Config;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() {
    let config = Config::new(); // WARN: Panic if envs is not exists!

    let db = PgPoolOptions::new()
        .max_connections(100)
        .min_connections(2)
        .idle_timeout(Duration::from_mins(1))
        .test_before_acquire(true)
        .acquire_timeout(Duration::from_mins(1))
        .connect(&config.db_url)
        .await
        .expect("Database must be ok");

    let user_repo = Arc::new(UserRepoPG::new(db));
    let hasher = Arc::new(Argon2Hasher::new());

    let user_registration_uc = UserRegistrationUseCase::new(hasher, user_repo);
    let user_service = UserService::new(user_registration_uc);

    let state = Arc::new(ApiState::new(config, user_service));

    let app = adapters::app_routes(state);

    let addr = "0.0.0.0:3000";
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Port 3000 available");

    println!(" -- Listening on {addr}");
    axum::serve(listener, app.into_make_service())
        .await
        .expect("Serving failed")
}
