//! The catch-all endpoint: reads the raw request, calls navigator with `awc`, streams the answer
//! back. Bytes cross untouched: `awc` is built without compression and `no_decompress` stops it
//! from adding `Accept-Encoding` on its own.

use std::time::Duration;

use actix_web::http::StatusCode;
use actix_web::http::header::{HeaderName, HeaderValue};
use actix_web::{HttpRequest, HttpResponse, web};
use awc::error::{ConnectError, SendRequestError};
use awc::{Client, Connector};
use futures_util::StreamExt;

use super::header_filter::{Headers, filter_for_navigator, forwards_to_client};
use super::navigator_url::navigator_url;

/// What the endpoint needs: the HTTP client to navigator and the forwarding settings.
pub(crate) struct Forwarder {
    client: Client,
    base_url: String,
    body_limit_bytes: usize,
    timeout: Duration,
}

impl Forwarder {
    /// `timeout` bounds the connection and the wait for navigator's response headers.
    pub(crate) fn new(base_url: String, body_limit_bytes: usize, timeout: Duration) -> Self {
        Self {
            // Navigator's 3xx go back to the client as they are: the gateway never follows them.
            client: Client::builder()
                .connector(Connector::new().timeout(timeout))
                .disable_redirects()
                .finish(),
            base_url,
            body_limit_bytes,
            timeout,
        }
    }
}

pub(crate) async fn forward(
    request: HttpRequest,
    mut payload: web::Payload,
    forwarder: web::Data<Forwarder>,
) -> HttpResponse {
    // `web::Payload` is the raw stream: no decoding by `Content-Encoding`.
    let mut body = web::BytesMut::new();
    while let Some(chunk) = payload.next().await {
        let Ok(chunk) = chunk else {
            return HttpResponse::BadRequest().finish();
        };
        if body.len() + chunk.len() > forwarder.body_limit_bytes {
            return HttpResponse::PayloadTooLarge().finish();
        }
        body.extend_from_slice(&chunk);
    }

    let url = navigator_url(
        &forwarder.base_url,
        request.uri().path(),
        request.uri().query(),
    );
    let client_headers: Headers = request
        .headers()
        .iter()
        .map(|(name, value)| (name.as_str().to_owned(), value.as_bytes().to_vec()))
        .collect();
    let mut upstream = forwarder
        .client
        .request(request.method().clone(), url)
        .timeout(forwarder.timeout)
        .no_decompress();
    for (name, value) in filter_for_navigator(client_headers) {
        if let (Ok(name), Ok(value)) = (
            HeaderName::from_bytes(name.as_bytes()),
            HeaderValue::from_bytes(&value),
        ) {
            upstream = upstream.append_header((name, value));
        }
    }

    match upstream.send_body(body.freeze()).await {
        Ok(answer) => {
            let mut response = HttpResponse::build(answer.status());
            for (name, value) in answer.headers() {
                if forwards_to_client(name.as_str()) {
                    response.append_header((name.clone(), value.clone()));
                }
            }
            response.streaming(answer)
        }
        Err(error) => failure_status(&error).into_response(),
    }
}

/// Any timeout, connecting included, is a 504; every other failure is a 502.
fn failure_status(error: &SendRequestError) -> Failure {
    match error {
        SendRequestError::Timeout | SendRequestError::Connect(ConnectError::Timeout) => {
            Failure::Timeout
        }
        _ => Failure::Unreachable,
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Failure {
    Unreachable,
    Timeout,
}

impl Failure {
    /// The body is generic on purpose: nothing about navigator leaks.
    fn into_response(self) -> HttpResponse {
        match self {
            Failure::Unreachable => {
                HttpResponse::build(StatusCode::BAD_GATEWAY).body("Bad Gateway")
            }
            Failure::Timeout => {
                HttpResponse::build(StatusCode::GATEWAY_TIMEOUT).body("Gateway Timeout")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn response_and_connect_timeouts_are_timeouts_other_failures_are_unreachable() {
        assert_eq!(failure_status(&SendRequestError::Timeout), Failure::Timeout);
        assert_eq!(
            failure_status(&SendRequestError::Connect(ConnectError::Timeout)),
            Failure::Timeout
        );
        assert_eq!(
            failure_status(&SendRequestError::Connect(ConnectError::Unresolved)),
            Failure::Unreachable
        );
    }
}
