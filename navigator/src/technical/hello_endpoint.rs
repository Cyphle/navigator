use actix_web::{HttpResponse, Responder, get};
use serde::Serialize;

#[derive(Serialize)]
struct HelloView {
    message: &'static str,
}

/// Greeting that proves a request reaches navigator.
#[get("/hello")]
pub(crate) async fn hello() -> impl Responder {
    HttpResponse::Ok().json(HelloView {
        message: "Hello from navigator",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{App, http::StatusCode, test};
    use serde_json::Value;

    #[actix_web::test]
    async fn hello_answers_200_with_a_json_message() {
        let app = test::init_service(App::new().service(hello)).await;

        let response =
            test::call_service(&app, test::TestRequest::get().uri("/hello").to_request()).await;

        assert_eq!(response.status(), StatusCode::OK);
        let body: Value = test::read_body_json(response).await;
        assert_eq!(body["message"], "Hello from navigator");
    }
}
