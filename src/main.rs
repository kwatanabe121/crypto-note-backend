use crypto_note::presentation::handler::create_handler;

#[tokio::main]
async fn main() {
    let app = create_handler();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("failed to bind port 8080");

    axum::serve(listener, app).await.expect("server failed");
}
