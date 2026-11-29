use axum::Router;
use tower_http::cors::CorsLayer;

mod constants;
mod endpoints;
mod models;
mod report;
mod repository;
mod utility;

#[tokio::main]
async fn main() {
    let cors = CorsLayer::permissive(); // allows everything (for dev)
    let app: Router = Router::new().merge(repository::router()).layer(cors);

    let address = std::env::var("BIND_ADDR").unwrap_or_else(|_| constants::AXUM_ADDR.into());
    let listener = tokio::net::TcpListener::bind(address).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
