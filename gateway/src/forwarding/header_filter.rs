//! Which headers cross the gateway, in each direction.

/// Header names and raw values, in order.
pub(crate) type Headers = Vec<(String, Vec<u8>)>;

/// Headers meaningful for one connection only (RFC 9110), never forwarded. `host` and
/// `content-length` belong here too: the HTTP client sets them for the target and the body.
/// `expect` too: the body is buffered, so navigator never needs to be asked to wait for it.
const CONNECTION_HEADERS: [&str; 12] = [
    "connection",
    "keep-alive",
    "proxy-connection",
    "proxy-authenticate",
    "proxy-authorization",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
    "expect",
    "host",
    "content-length",
];

fn is_connection_header(name: &str) -> bool {
    CONNECTION_HEADERS
        .iter()
        .any(|header| name.eq_ignore_ascii_case(header))
}

/// The client's headers that go to navigator: no connection header, no header named in a
/// `Connection` value, no `Cookie`, `Authorization`, `Forwarded` or `X-Forwarded-*`.
pub(crate) fn filter_for_navigator(headers: Headers) -> Headers {
    let named_in_connection: Vec<String> = headers
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case("connection"))
        .flat_map(|(_, value)| {
            String::from_utf8_lossy(value)
                .split(',')
                .map(|token| token.trim().to_ascii_lowercase())
                .collect::<Vec<_>>()
        })
        .collect();
    headers
        .into_iter()
        .filter(|(name, _)| {
            !is_connection_header(name)
                && !named_in_connection.contains(&name.to_ascii_lowercase())
                && !name.eq_ignore_ascii_case("cookie")
                && !name.eq_ignore_ascii_case("authorization")
                && !name.eq_ignore_ascii_case("forwarded")
                && !name.to_ascii_lowercase().starts_with("x-forwarded-")
        })
        .collect()
}

/// Whether a navigator's header goes back to the client: no connection header, no `Set-Cookie`.
pub(crate) fn forwards_to_client(name: &str) -> bool {
    !is_connection_header(name) && !name.eq_ignore_ascii_case("set-cookie")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(names: &[&str]) -> Headers {
        names
            .iter()
            .map(|name| ((*name).to_owned(), b"v".to_vec()))
            .collect()
    }

    fn names(headers: &Headers) -> Vec<&str> {
        headers.iter().map(|(name, _)| name.as_str()).collect()
    }

    #[test]
    fn filter_for_navigator_drops_connection_headers_cookie_authorization_forwarded_and_x_forwarded()
     {
        for dropped in CONNECTION_HEADERS.into_iter().chain([
            "Cookie",
            "Authorization",
            "Forwarded",
            "X-Forwarded-For",
            "x-forwarded-host",
        ]) {
            assert!(
                filter_for_navigator(headers(&[dropped])).is_empty(),
                "{dropped} must be dropped"
            );
            assert!(
                filter_for_navigator(headers(&[&dropped.to_uppercase()])).is_empty(),
                "{dropped} must be dropped, in any case"
            );
        }
        let kept = headers(&["Accept", "Content-Type", "Set-Cookie", "X-Request-Id"]);
        assert_eq!(filter_for_navigator(kept).len(), 4);
    }

    #[test]
    fn filter_for_navigator_drops_the_headers_named_in_connection() {
        let mut request = headers(&["Accept", "X-Hop", "X-Other", "X-Kept"]);
        request.push(("Connection".to_owned(), b"close, x-hop".to_vec()));
        request.push(("connection".to_owned(), b"X-Other".to_vec()));

        let filtered = filter_for_navigator(request);

        assert_eq!(names(&filtered), ["Accept", "X-Kept"]);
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
