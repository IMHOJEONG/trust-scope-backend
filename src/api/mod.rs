mod health;
mod scans;

use axum::Router;

pub fn router() -> Router<crate::app::AppState> {
    Router::new().merge(health::router()).merge(scans::router())
}
