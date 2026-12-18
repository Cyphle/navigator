//! The gateway, started as a real process. Against a WireMock container standing in for
//! navigator: what navigator answers comes back through the gateway unchanged. Against an
//! unreachable navigator (no container): `/liveness` and `/readiness` still answer, other requests are forwarded and fail with 502.

mod gateway_process;
mod wiremock_navigator;

use awc::Client;
use gateway_process::GatewayProcess;
use wiremock_navigator::WireMockNavigator;

const OK_BODY: &str = r#"{"message":"hello","items":[1,2,3]}"#;
const NOT_FOUND_BODY: &str = r#"{"error":"not found","path":"/missing"}"#;
const DEAD_NAVIGATOR_URL: &str = "http://127.0.0.1:1";

#[actix_web::test]
async fn a_200_with_its_json_body_comes_back_unchanged() {
    let navigator = WireMockNavigator::start().await;
    navigator.stub_get("/hello", 200, OK_BODY).await;
    let gateway = GatewayProcess::start(navigator.url());

    let mut response = Client::default()
        .get(format!("{}/hello", gateway.url()))
        .send()
        .await
        .expect("gateway answers");

    assert_eq!(response.status().as_u16(), 200);
    assert_eq!(
        response.headers().get("content-type").unwrap(),
        "application/json"
    );
    assert_eq!(response.body().await.unwrap(), OK_BODY.as_bytes());
    assert_eq!(navigator.received_paths().await, ["/hello"]);
}

#[actix_web::test]
async fn a_404_with_its_body_comes_back_unchanged() {
    let navigator = WireMockNavigator::start().await;
    navigator.stub_get("/missing", 404, NOT_FOUND_BODY).await;
    let gateway = GatewayProcess::start(navigator.url());

    let mut response = Client::default()
        .get(format!("{}/missing", gateway.url()))
        .send()
        .await
        .expect("gateway answers");

    assert_eq!(response.status().as_u16(), 404);
    assert_eq!(
        response.headers().get("content-type").unwrap(),
        "application/json"
    );
    assert_eq!(response.body().await.unwrap(), NOT_FOUND_BODY.as_bytes());
    assert_eq!(navigator.received_paths().await, ["/missing"]);
}

#[actix_web::test]
async fn liveness_answers_200_while_navigator_is_unreachable() {
    let gateway = GatewayProcess::start(DEAD_NAVIGATOR_URL);

    let mut response = Client::default()
        .get(format!("{}/liveness", gateway.url()))
        .send()
        .await
        .expect("gateway answers");

    assert_eq!(response.status().as_u16(), 200);
    assert!(response.body().await.unwrap().is_empty());
}

#[actix_web::test]
async fn readiness_answers_200_while_navigator_is_unreachable() {
    let gateway = GatewayProcess::start(DEAD_NAVIGATOR_URL);

    let mut response = Client::default()
        .get(format!("{}/readiness", gateway.url()))
        .send()
        .await
        .expect("gateway answers");

    assert_eq!(response.status().as_u16(), 200);
    assert!(response.body().await.unwrap().is_empty());
}

#[actix_web::test]
async fn health_is_forwarded_and_fails_with_502_while_navigator_is_unreachable() {
    let gateway = GatewayProcess::start(DEAD_NAVIGATOR_URL);

    let response = Client::default()
        .get(format!("{}/health", gateway.url()))
        .send()
        .await
        .expect("gateway answers");

    assert_eq!(response.status().as_u16(), 502);
}
