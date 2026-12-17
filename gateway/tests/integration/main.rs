//! The gateway, started as a real process, against a stub navigator: what navigator answers comes
//! back through the gateway unchanged.

mod gateway_process;
mod stub_navigator;

use awc::Client;
use gateway_process::GatewayProcess;
use stub_navigator::StubNavigator;

const OK_BODY: &str = r#"{"message":"hello","items":[1,2,3]}"#;
const NOT_FOUND_BODY: &str = r#"{"error":"not found","path":"/missing"}"#;

#[actix_web::test]
async fn a_200_with_its_json_body_comes_back_unchanged() {
    let navigator = StubNavigator::start(200, "OK", OK_BODY);
    let gateway = GatewayProcess::start(&navigator.url());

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
    assert_eq!(navigator.received_paths(), ["/hello"]);
}

#[actix_web::test]
async fn a_404_with_its_body_comes_back_unchanged() {
    let navigator = StubNavigator::start(404, "Not Found", NOT_FOUND_BODY);
    let gateway = GatewayProcess::start(&navigator.url());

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
    assert_eq!(navigator.received_paths(), ["/missing"]);
}
