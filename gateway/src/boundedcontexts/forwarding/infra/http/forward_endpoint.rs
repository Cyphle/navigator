//! The catch-all endpoint: sends the request to navigator and returns its answer.

use std::time::Duration;

use actix_web::{HttpRequest, HttpResponse, web};
use awc::Client;
use awc::error::SendRequestError;

use crate::boundedcontexts::forwarding::domain::header_filter::{
    forwards_to_client, forwards_to_navigator,
};
use crate::boundedcontexts::forwarding::domain::navigator_url::navigator_url;

/// What the endpoint needs to reach navigator.
pub(crate) struct Navigator {
    pub(crate) base_url: String,
    pub(crate) timeout: Duration,
}

pub(crate) async fn forward(
    request: HttpRequest,
    body: web::Bytes,
    navigator: web::Data<Navigator>,
    client: web::Data<Client>,
) -> HttpResponse {
    let url = navigator_url(
        &navigator.base_url,
        request.uri().path(),
        request.uri().query(),
    );
    let mut upstream = client.request(request.method().clone(), url);
    upstream = upstream.timeout(navigator.timeout);
    for (name, value) in request.headers() {
        if forwards_to_navigator(name.as_str()) {
            upstream = upstream.append_header((name.clone(), value.clone()));
        }
    }

    match upstream.send_body(body).await {
        Ok(answer) => {
            let mut response = HttpResponse::build(answer.status());
            for (name, value) in answer.headers() {
                if forwards_to_client(name.as_str()) {
                    response.append_header((name.clone(), value.clone()));
                }
            }
            response.streaming(answer)
        }
        Err(SendRequestError::Timeout) => HttpResponse::GatewayTimeout().body("Gateway Timeout"),
        Err(_) => HttpResponse::BadGateway().body("Bad Gateway"),
    }
}
