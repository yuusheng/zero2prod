use sqlx::{Connection, PgConnection, PgPool};
use tokio::net::TcpListener;
use zero2prod::{configuration::get_configuration, startup::run};

#[tokio::main]
async fn main() {
    let settings = get_configuration().expect("Failed to load configuration.yaml");
    let connect = PgPool::connect(&settings.database.connection_string())
        .await
        .expect("Failed to connect to database");

    let listener = TcpListener::bind("127.0.0.1:8000")
        .await
        .expect("Failed to bind random port");

    match run(listener, connect).await {
        Ok(_) => {
            println!("Server terminated gracefully");
        }
        Err(e) => {
            eprintln!("Internal server error: {}", e);
        }
    };
}
