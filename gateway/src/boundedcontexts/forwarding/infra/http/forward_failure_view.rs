//! What the client sees when navigator gives no answer.

use actix_web::http::StatusCode;

use crate::boundedcontexts::forwarding::domain::navigator::NavigatorError;

/// Status and body of the answer to the client. The body is generic on purpose: nothing about
/// navigator leaks.
pub(super) fn failure_view(error: &NavigatorError) -> (StatusCode, &'static str) {
    match error {
        NavigatorError::Unreachable => (StatusCode::BAD_GATEWAY, "Bad Gateway"),
        NavigatorError::Timeout => (StatusCode::GATEWAY_TIMEOUT, "Gateway Timeout"),
    }
}
