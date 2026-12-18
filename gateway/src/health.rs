//! The gateway's own health: answered locally, never forwarded, independent of navigator.

use actix_web::{HttpResponse, get};

#[get("/health")]
pub(crate) async fn get_health() -> HttpResponse {
    HttpResponse::Ok().finish()
}
