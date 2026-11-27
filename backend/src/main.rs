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

    let listener = tokio::net::TcpListener::bind(constants::AXUM_ADDR)
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}
