//! Why the client gets no answer from navigator.

use super::navigator::NavigatorError;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ForwardFailure {
    BadGateway,
    GatewayTimeout,
}

impl From<NavigatorError> for ForwardFailure {
    fn from(error: NavigatorError) -> Self {
        match error {
            NavigatorError::Unreachable => Self::BadGateway,
            NavigatorError::Timeout => Self::GatewayTimeout,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unreachable_navigator_is_a_bad_gateway_and_a_timeout_a_gateway_timeout() {
        assert_eq!(
            ForwardFailure::from(NavigatorError::Unreachable),
            ForwardFailure::BadGateway
        );
        assert_eq!(
            ForwardFailure::from(NavigatorError::Timeout),
            ForwardFailure::GatewayTimeout
        );
    }
}
