//! What the client sees when navigator gives no answer.

use actix_web::http::StatusCode;

use crate::boundedcontexts::forwarding::domain::forward_failure::ForwardFailure;

/// Status and body of the answer to the client. The body is generic on purpose: nothing about
/// navigator leaks.
pub(super) fn failure_view(failure: &ForwardFailure) -> (StatusCode, &'static str) {
    match failure {
        ForwardFailure::BadGateway => (StatusCode::BAD_GATEWAY, "Bad Gateway"),
        ForwardFailure::GatewayTimeout => (StatusCode::GATEWAY_TIMEOUT, "Gateway Timeout"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bad_gateway_is_a_502_and_a_gateway_timeout_a_504() {
        assert_eq!(
            failure_view(&ForwardFailure::BadGateway),
            (StatusCode::BAD_GATEWAY, "Bad Gateway")
        );
        assert_eq!(
            failure_view(&ForwardFailure::GatewayTimeout),
            (StatusCode::GATEWAY_TIMEOUT, "Gateway Timeout")
        );
    }
}
