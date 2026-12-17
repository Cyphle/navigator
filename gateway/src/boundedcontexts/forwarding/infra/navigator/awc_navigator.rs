//! The port to navigator, over HTTP with `awc`. Bytes cross untouched: `awc` is built without
//! compression and `no_decompress` stops it from adding `Accept-Encoding` on its own.

use std::io;
use std::time::Duration;

use awc::error::{ConnectError, SendRequestError};
use awc::http::Method;
use awc::http::header::{HeaderName, HeaderValue};
use awc::{Client, Connector};
use futures_core::Stream;

use crate::boundedcontexts::forwarding::domain::navigator::{
    AnswerBody, NavigatorAnswer, NavigatorError, NavigatorPort, NavigatorRequest,
};

pub(crate) struct AwcNavigator {
    client: Client,
    timeout: Duration,
}

impl AwcNavigator {
    /// `timeout` bounds the connection and the wait for navigator's response headers.
    pub(crate) fn new(timeout: Duration) -> Self {
        let connector = Connector::new().timeout(timeout);
        Self {
            // Navigator's 3xx go back to the client as they are: the gateway never follows them.
            client: Client::builder()
                .connector(connector)
                .disable_redirects()
                .finish(),
            timeout,
        }
    }
}

impl NavigatorPort for AwcNavigator {
    async fn send(&self, request: NavigatorRequest) -> Result<NavigatorAnswer, NavigatorError> {
        // The method was parsed by actix from the client's request: it is a valid token.
        let method = Method::from_bytes(request.method.as_bytes())
            .expect("the method comes from an already parsed request");
        let mut upstream = self
            .client
            .request(method, request.url)
            .timeout(self.timeout)
            .no_decompress();
        for (name, value) in &request.headers {
            if let (Ok(name), Ok(value)) = (
                HeaderName::from_bytes(name.as_bytes()),
                HeaderValue::from_bytes(value),
            ) {
                upstream = upstream.append_header((name, value));
            }
        }

        let answer = upstream
            .send_body(request.body)
            .await
            .map_err(navigator_error)?;
        let headers = answer
            .headers()
            .iter()
            .map(|(name, value)| (name.as_str().to_owned(), value.as_bytes().to_vec()))
            .collect();
        let status = answer.status().as_u16();
        let body: AnswerBody = Box::pin(MapErr(answer));
        Ok(NavigatorAnswer {
            status,
            headers,
            body,
        })
    }
}

/// Any timeout, connecting included, is a `Timeout`; every other failure is `Unreachable`.
fn navigator_error(error: SendRequestError) -> NavigatorError {
    match error {
        SendRequestError::Timeout | SendRequestError::Connect(ConnectError::Timeout) => {
            NavigatorError::Timeout
        }
        _ => NavigatorError::Unreachable,
    }
}

/// Turns the client's payload errors into `io::Error`.
struct MapErr<S>(S);

impl<S> Stream for MapErr<S>
where
    S: Stream<Item = Result<bytes::Bytes, awc::error::PayloadError>> + Unpin,
{
    type Item = Result<bytes::Bytes, io::Error>;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        std::pin::Pin::new(&mut self.0)
            .poll_next(cx)
            .map(|item| item.map(|chunk| chunk.map_err(io::Error::other)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn response_and_connect_timeouts_are_timeouts_other_failures_are_unreachable() {
        assert_eq!(
            navigator_error(SendRequestError::Timeout),
            NavigatorError::Timeout
        );
        assert_eq!(
            navigator_error(SendRequestError::Connect(ConnectError::Timeout)),
            NavigatorError::Timeout
        );
        assert_eq!(
            navigator_error(SendRequestError::Connect(ConnectError::Unresolved)),
            NavigatorError::Unreachable
        );
    }
}
