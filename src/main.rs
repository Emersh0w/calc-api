mod models;
mod routes;
mod docs;

use crate::docs::ApiDoc;
use crate::routes::calculate::calculate;

use axum::routing::get;
use utoipa::OpenApi; 
use utoipa_swagger_ui::SwaggerUi;


use std::env;
use dotenvy::dotenv;

#[tokio::main]
async fn main() {
    // Load .env (does nothing in production if the file does not exist)
    dotenv().ok();

    // If Deployment sets PORT, use it. Otherwise default to 3000
    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{}", port);

    let swagger_router: axum::Router = SwaggerUi::new("/swagger-ui")
        .url("/api-docs/openapi.json", ApiDoc::openapi())
        .into();

    let app = axum::Router::new()
        .merge(swagger_router)
        .route("/calc", get(calculate));

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind port");

    println!("API Calculator: http://localhost:{}/", port);
    println!("Swagger Docs: http://localhost:{}/swagger-ui", port);

    axum::serve(listener, app).await.unwrap();
}
