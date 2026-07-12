mod health;
mod scans;

use axum::Router;

pub fn public_router() -> Router<crate::app::AppState> {
    Router::new().merge(health::router())
}

pub fn protected_router() -> Router<crate::app::AppState> {
    Router::new().merge(scans::router())
}
