//! What the gateway needs from navigator: a port, implemented by the infra.

use std::io;
use std::pin::Pin;

use bytes::Bytes;
use futures_core::Stream;

/// Header names and raw values, in order.
pub(crate) type Headers = Vec<(String, Vec<u8>)>;

/// The answer's body, as it arrives.
pub(crate) type AnswerBody = Pin<Box<dyn Stream<Item = Result<Bytes, io::Error>>>>;

/// A request ready for navigator: the target URL is final, the headers are already filtered.
pub(crate) struct NavigatorRequest {
    pub(crate) method: String,
    pub(crate) url: String,
    pub(crate) headers: Headers,
    pub(crate) body: Bytes,
}

/// What navigator answered, unfiltered.
pub(crate) struct NavigatorAnswer {
    pub(crate) status: u16,
    pub(crate) headers: Headers,
    pub(crate) body: AnswerBody,
}

/// Why navigator gave no answer.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum NavigatorError {
    Unreachable,
    Timeout,
}

pub(crate) trait NavigatorPort {
    async fn send(&self, request: NavigatorRequest) -> Result<NavigatorAnswer, NavigatorError>;
}
