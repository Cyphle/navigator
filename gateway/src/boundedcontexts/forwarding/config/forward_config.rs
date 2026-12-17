/// What the forwarding needs: navigator's base URL and the limit on the request body, as sent on
/// the wire.
pub(crate) struct ForwardConfig {
    pub(crate) base_url: String,
    pub(crate) body_limit_bytes: usize,
}
