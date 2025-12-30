use tokio::net::TcpListener;
use zero2prod::run;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:8000")
        .await
        .expect("Failed to bind random port");

    match run(listener).await {
        Ok(_) => {
            println!("Server terminated gracefully");
        }
        Err(e) => {
            eprintln!("Internal server error: {}", e);
        }
    };
}
