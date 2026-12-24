mod routes;

use std::{net::SocketAddr, sync::Arc};

use axum::{
    Json,
    extract::Request,
    http::StatusCode,
    middleware::{self, Next},
    response::Response,
};
use tower_governor::{GovernorLayer, governor::GovernorConfigBuilder};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{App, config::Config, telemetry::trace};
use routes::ApiDoc;

/// Starts the API.
pub async fn start_api(app: Arc<App>) {
    // ratelimiter
    let governor_conf = Arc::new(
        GovernorConfigBuilder::default()
            .per_second(5)
            .burst_size(100)
            .use_headers()
            .finish()
            .unwrap(),
    );

    let limiter = governor_conf.limiter().clone();
    tokio::spawn(async move {
        let interval = std::time::Duration::from_secs(60);
        loop {
            tokio::time::sleep(interval).await;
            limiter.retain_recent();
        }
    });

    let router = routes::all_routes()
        .merge(SwaggerUi::new("/docs").url("/api/docs/openapi.json", ApiDoc::openapi()))
        .fallback(not_found)
        .layer(GovernorLayer::new(governor_conf))
        .layer(middleware::from_fn(trace_request))
        .with_state(app);

    let addr = SocketAddr::from(([0, 0, 0, 0], Config::get().port));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    tracing::info!("API listening on {addr}");
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}

async fn trace_request(request: Request, next: Next) -> Response {
    trace("api_request", next.run(request)).await
}

async fn not_found() -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::NOT_FOUND,
        Json(serde_json::json!({ "message": "Not found" })),
    )
}
