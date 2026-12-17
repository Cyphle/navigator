//! Forwards a client's request to navigator and returns its answer.

use bytes::Bytes;

use crate::boundedcontexts::forwarding::domain::header_filter::{
    filter_for_navigator, forwards_to_client,
};
use crate::boundedcontexts::forwarding::domain::navigator::{
    Headers, NavigatorAnswer, NavigatorError, NavigatorPort, NavigatorRequest,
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
) -> Result<NavigatorAnswer, NavigatorError> {
    let headers = filter_for_navigator(request.headers);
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

    use futures_util::stream;

    use crate::boundedcontexts::forwarding::domain::navigator::AnswerBody;

    use super::*;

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

    fn empty_body() -> AnswerBody {
        Box::pin(stream::empty())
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
            .unwrap_or_else(|error| panic!("expected an answer, got {error:?}"));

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
}
