//! Which headers cross the gateway, in each direction.

/// Headers meaningful for one connection only (RFC 9110), never forwarded. `host` and
/// `content-length` belong here too: the HTTP client sets them for the target and the body.
const CONNECTION_HEADERS: [&str; 11] = [
    "connection",
    "keep-alive",
    "proxy-connection",
    "proxy-authenticate",
    "proxy-authorization",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
    "host",
    "content-length",
];

fn is_connection_header(name: &str) -> bool {
    CONNECTION_HEADERS
        .iter()
        .any(|header| name.eq_ignore_ascii_case(header))
}

/// Whether a client's header goes to navigator: no connection header, no `Cookie`, no
/// `Authorization`, no `X-Forwarded-*`.
pub(crate) fn forwards_to_navigator(name: &str) -> bool {
    !is_connection_header(name)
        && !name.eq_ignore_ascii_case("cookie")
        && !name.eq_ignore_ascii_case("authorization")
        && !name.to_ascii_lowercase().starts_with("x-forwarded-")
}

/// Whether a navigator's header goes back to the client: no connection header, no `Set-Cookie`.
pub(crate) fn forwards_to_client(name: &str) -> bool {
    !is_connection_header(name) && !name.eq_ignore_ascii_case("set-cookie")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwards_to_navigator_drops_every_connection_header_cookie_authorization_and_x_forwarded() {
        for dropped in CONNECTION_HEADERS.into_iter().chain([
            "Cookie",
            "Authorization",
            "X-Forwarded-For",
            "x-forwarded-host",
        ]) {
            assert!(!forwards_to_navigator(dropped), "{dropped} must be dropped");
            assert!(
                !forwards_to_navigator(&dropped.to_uppercase()),
                "{dropped} must be dropped, in any case"
            );
        }
        for kept in ["Accept", "Content-Type", "Set-Cookie", "X-Request-Id"] {
            assert!(forwards_to_navigator(kept), "{kept} must be kept");
        }
    }

    #[test]
    fn forwards_to_client_drops_every_connection_header_and_set_cookie() {
        for dropped in CONNECTION_HEADERS
            .into_iter()
            .chain(["Set-Cookie", "set-cookie"])
        {
            assert!(!forwards_to_client(dropped), "{dropped} must be dropped");
        }
        for kept in ["Content-Type", "Cookie", "Authorization", "X-Forwarded-For"] {
            assert!(forwards_to_client(kept), "{kept} must be kept");
        }
    }
}
