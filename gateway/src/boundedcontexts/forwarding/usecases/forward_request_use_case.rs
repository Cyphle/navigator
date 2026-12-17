//! Forwards a client's request to navigator and returns its answer.

use bytes::Bytes;

use crate::boundedcontexts::forwarding::domain::forward_failure::ForwardFailure;
use crate::boundedcontexts::forwarding::domain::header_filter::{
    forwards_to_client, forwards_to_navigator,
};
use crate::boundedcontexts::forwarding::domain::navigator_port::{
    Headers, NavigatorAnswer, NavigatorPort, NavigatorRequest,
};
use crate::boundedcontexts::forwarding::domain::navigator_url::navigator_url;

/// The client's request, as the endpoint read it.
pub(crate) struct ClientRequest<'a> {
    pub(crate) method: &'a str,
    pub(crate) path: &'a str,
    pub(crate) query: Option<&'a str>,
    pub(crate) headers: Headers,
    pub(crate) body: Bytes,
}

pub(crate) async fn forward_request<P: NavigatorPort>(
    navigator: &P,
    base_url: &str,
    request: ClientRequest<'_>,
) -> Result<NavigatorAnswer, ForwardFailure> {
    let headers = request
        .headers
        .into_iter()
        .filter(|(name, _)| forwards_to_navigator(name))
        .collect();
    let answer = navigator
        .send(NavigatorRequest {
            method: request.method.to_owned(),
            url: navigator_url(base_url, request.path, request.query),
            headers,
            body: request.body,
        })
        .await?;
    Ok(NavigatorAnswer {
        headers: answer
            .headers
            .into_iter()
            .filter(|(name, _)| forwards_to_client(name))
            .collect(),
        ..answer
    })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use futures_core::Stream;

    use super::*;
    use crate::boundedcontexts::forwarding::domain::navigator_port::NavigatorError;

    struct FakeNavigator {
        outcome: RefCell<Option<Result<NavigatorAnswer, NavigatorError>>>,
        received: RefCell<Option<NavigatorRequest>>,
    }

    impl FakeNavigator {
        fn answering(outcome: Result<NavigatorAnswer, NavigatorError>) -> Self {
            Self {
                outcome: RefCell::new(Some(outcome)),
                received: RefCell::new(None),
            }
        }
    }

    impl NavigatorPort for FakeNavigator {
        async fn send(&self, request: NavigatorRequest) -> Result<NavigatorAnswer, NavigatorError> {
            *self.received.borrow_mut() = Some(request);
            self.outcome.borrow_mut().take().expect("one call only")
        }
    }

    fn empty_body() -> Pin<Box<dyn Stream<Item = Result<Bytes, std::io::Error>>>> {
        Box::pin(Empty)
    }

    use std::pin::Pin;
    use std::task::{Context, Poll};

    struct Empty;

    impl Stream for Empty {
        type Item = Result<Bytes, std::io::Error>;
        fn poll_next(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Option<Self::Item>> {
            Poll::Ready(None)
        }
    }

    fn header(name: &str, value: &str) -> (String, Vec<u8>) {
        (name.to_owned(), value.as_bytes().to_vec())
    }

    fn client_request() -> ClientRequest<'static> {
        ClientRequest {
            method: "POST",
            path: "/api/items",
            query: Some("a=1"),
            headers: vec![
                header("Content-Type", "application/json"),
                header("Content-Encoding", "gzip"),
                header("Cookie", "session=1"),
                header("Connection", "close"),
            ],
            body: Bytes::from_static(b"\x1f\x8bcompressed"),
        }
    }

    #[actix_web::test]
    async fn forwards_method_url_body_and_filtered_headers_and_filters_the_answer() {
        let navigator = FakeNavigator::answering(Ok(NavigatorAnswer {
            status: 201,
            headers: vec![
                header("Content-Encoding", "gzip"),
                header("Set-Cookie", "a=b"),
            ],
            body: empty_body(),
        }));

        let answer = forward_request(&navigator, "http://navigator:8081/", client_request())
            .await
            .unwrap_or_else(|failure| panic!("expected an answer, got {failure:?}"));

        let received = navigator.received.borrow_mut().take().expect("a call");
        assert_eq!(received.method, "POST");
        assert_eq!(received.url, "http://navigator:8081/api/items?a=1");
        assert_eq!(received.body, Bytes::from_static(b"\x1f\x8bcompressed"));
        assert_eq!(
            received.headers,
            vec![
                header("Content-Type", "application/json"),
                header("Content-Encoding", "gzip")
            ]
        );
        assert_eq!(answer.status, 201);
        assert_eq!(answer.headers, vec![header("Content-Encoding", "gzip")]);
    }

    #[actix_web::test]
    async fn an_unreachable_navigator_is_a_bad_gateway() {
        let navigator = FakeNavigator::answering(Err(NavigatorError::Unreachable));

        let failure = forward_request(&navigator, "http://navigator", client_request())
            .await
            .err()
            .expect("a failure");

        assert_eq!(failure, ForwardFailure::BadGateway);
    }

    #[actix_web::test]
    async fn a_navigator_timeout_is_a_gateway_timeout() {
        let navigator = FakeNavigator::answering(Err(NavigatorError::Timeout));

        let failure = forward_request(&navigator, "http://navigator", client_request())
            .await
            .err()
            .expect("a failure");

        assert_eq!(failure, ForwardFailure::GatewayTimeout);
    }
}
