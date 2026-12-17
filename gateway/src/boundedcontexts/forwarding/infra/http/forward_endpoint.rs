//! The catch-all endpoint: HTTP in, HTTP out, around the forwarding use case.

use actix_web::http::StatusCode;
use actix_web::{HttpRequest, HttpResponse, web};
use futures_util::StreamExt;

use crate::boundedcontexts::forwarding::infra::navigator::AwcNavigator;
use crate::boundedcontexts::forwarding::usecases::forward_request_use_case::{
    ClientRequest, forward_request,
};

/// What the endpoint needs: navigator's base URL and the limit on the request body, as sent on
/// the wire.
pub(crate) struct ForwardConfig {
    pub(crate) base_url: String,
    pub(crate) body_limit_bytes: usize,
}

pub(crate) async fn forward(
    request: HttpRequest,
    mut payload: web::Payload,
    config: web::Data<ForwardConfig>,
    navigator: web::Data<AwcNavigator>,
) -> HttpResponse {
    // `web::Payload` is the raw stream: no decoding by `Content-Encoding`.
    let mut body = web::BytesMut::new();
    while let Some(chunk) = payload.next().await {
        let Ok(chunk) = chunk else {
            return HttpResponse::BadRequest().finish();
        };
        if body.len() + chunk.len() > config.body_limit_bytes {
            return HttpResponse::PayloadTooLarge().finish();
        }
        body.extend_from_slice(&chunk);
    }

    let client_request = ClientRequest {
        method: request.method().as_str(),
        path: request.uri().path(),
        query: request.uri().query(),
        headers: request
            .headers()
            .iter()
            .map(|(name, value)| (name.as_str().to_owned(), value.as_bytes().to_vec()))
            .collect(),
        body: body.freeze(),
    };
    match forward_request(navigator.get_ref(), &config.base_url, client_request).await {
        Ok(answer) => {
            let status = StatusCode::from_u16(answer.status).unwrap_or(StatusCode::BAD_GATEWAY);
            let mut response = HttpResponse::build(status);
            for (name, value) in answer.headers {
                if let (Ok(name), Ok(value)) = (
                    actix_web::http::header::HeaderName::from_bytes(name.as_bytes()),
                    actix_web::http::header::HeaderValue::from_bytes(&value),
                ) {
                    response.append_header((name, value));
                }
            }
            response.streaming(answer.body)
        }
        Err(failure) => HttpResponse::build(
            StatusCode::from_u16(failure.status()).unwrap_or(StatusCode::BAD_GATEWAY),
        )
        .body(failure.message()),
    }
}
