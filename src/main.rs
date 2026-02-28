use std::net::TcpListener;

use sqlx::PgPool;
use zero_to_prod::{configuration::Settings, startup::run};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let configuration = Settings::new().expect("Failed to read configuration.");

    let connection_pool = PgPool::connect(&configuration.database.connection_string())
        .await
        .expect("Failed to connect to Postgres.");

    let listener = TcpListener::bind("127.0.0.1:8000")?;

    run(listener, connection_pool)?.await
}
