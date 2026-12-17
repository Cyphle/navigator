//! The URL of a forwarded request.

/// Navigator's base URL + the request's path + its query. It is built from the configuration
/// and the request target only, never from the `Host` header.
pub(crate) fn navigator_url(base_url: &str, path: &str, query: Option<&str>) -> String {
    let base_url = base_url.trim_end_matches('/');
    match query {
        Some(query) => format!("{base_url}{path}?{query}"),
        None => format!("{base_url}{path}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigator_url_appends_path_and_query_to_the_base_url_and_has_no_host_input() {
        assert_eq!(
            navigator_url("http://127.0.0.1:8081/", "/api/items", Some("a=1&b=2")),
            "http://127.0.0.1:8081/api/items?a=1&b=2"
        );
        assert_eq!(
            navigator_url("http://127.0.0.1:8081", "/api/items", None),
            "http://127.0.0.1:8081/api/items"
        );
    }
}
