//! Liveness probe: the process is up. Answered locally, never forwarded, independent of navigator.

use actix_web::{HttpResponse, get};

#[get("/liveness")]
pub(crate) async fn get_liveness() -> HttpResponse {
    HttpResponse::Ok().finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{App, http::StatusCode, test};

    #[actix_web::test]
    async fn liveness_answers_200_with_an_empty_body() {
        let app = test::init_service(App::new().service(get_liveness)).await;

        let response =
            test::call_service(&app, test::TestRequest::get().uri("/liveness").to_request()).await;

        assert_eq!(response.status(), StatusCode::OK);
        assert!(test::read_body(response).await.is_empty());
    }
}
