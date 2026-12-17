//! What the client gets when navigator gives no answer.

use super::navigator_port::NavigatorError;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ForwardFailure {
    BadGateway,
    GatewayTimeout,
}

impl ForwardFailure {
    pub(crate) fn status(&self) -> u16 {
        match self {
            Self::BadGateway => 502,
            Self::GatewayTimeout => 504,
        }
    }

    /// Generic on purpose: nothing about navigator leaks.
    pub(crate) fn message(&self) -> &'static str {
        match self {
            Self::BadGateway => "Bad Gateway",
            Self::GatewayTimeout => "Gateway Timeout",
        }
    }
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
    fn unreachable_navigator_is_a_502_and_a_timeout_a_504() {
        let bad_gateway = ForwardFailure::from(NavigatorError::Unreachable);
        let timeout = ForwardFailure::from(NavigatorError::Timeout);

        assert_eq!(
            (bad_gateway.status(), bad_gateway.message()),
            (502, "Bad Gateway")
        );
        assert_eq!(
            (timeout.status(), timeout.message()),
            (504, "Gateway Timeout")
        );
    }
}
