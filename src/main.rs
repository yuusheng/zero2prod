use sqlx::PgPool;
use tokio::net::TcpListener;
use tracing::subscriber::set_global_default;
use tracing_bunyan_formatter::{BunyanFormattingLayer, JsonStorageLayer};
use tracing_subscriber::{EnvFilter, Registry, layer::SubscriberExt};
use zero2prod::{configuration::get_configuration, startup::run};

#[tokio::main]
async fn main() {
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::from("info"));
    let fomatting_layer = BunyanFormattingLayer::new("zero2prod".to_string(), std::io::stdout);
    let subscriber = Registry::default()
        .with(env_filter)
        .with(JsonStorageLayer)
        .with(fomatting_layer);

    set_global_default(subscriber).expect("Failed to set subscriber");

    let settings = get_configuration().expect("Failed to load configuration.yaml");
    let connect = PgPool::connect_lazy(&settings.database.connection_string())
        .expect("Failed to connect to database");

    tracing::info!(
        "connection string: {}",
        &settings.database.connection_string()
    );
    let addr = format!(
        "{}:{}",
        settings.application.host, settings.application.port
    );
    let listener = TcpListener::bind(addr)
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
