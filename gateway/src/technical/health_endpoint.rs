//! The gateway's own health: answered locally, never forwarded, independent of navigator.

use actix_web::{HttpResponse, get};

#[get("/health")]
pub(crate) async fn get_health() -> HttpResponse {
    HttpResponse::Ok().finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{App, http::StatusCode, test};

    #[actix_web::test]
    async fn health_answers_200_with_an_empty_body() {
        let app = test::init_service(App::new().service(get_health)).await;

        let response =
            test::call_service(&app, test::TestRequest::get().uri("/health").to_request()).await;

        assert_eq!(response.status(), StatusCode::OK);
        assert!(test::read_body(response).await.is_empty());
    }
}
