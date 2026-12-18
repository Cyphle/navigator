//! Readiness probe: the gateway can take traffic. Answered locally, never forwarded; checks no
//! dependency for now, so navigator's state is ignored.

use actix_web::{HttpResponse, get};

#[get("/readiness")]
pub(crate) async fn get_readiness() -> HttpResponse {
    HttpResponse::Ok().finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{App, http::StatusCode, test};

    #[actix_web::test]
    async fn readiness_answers_200_with_an_empty_body() {
        let app = test::init_service(App::new().service(get_readiness)).await;

        let response = test::call_service(
            &app,
            test::TestRequest::get().uri("/readiness").to_request(),
        )
        .await;

        assert_eq!(response.status(), StatusCode::OK);
        assert!(test::read_body(response).await.is_empty());
    }
}
