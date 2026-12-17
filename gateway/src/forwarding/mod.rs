//! Forwarding of every request to navigator, unchanged.

mod forward_endpoint;
mod header_filter;
mod navigator_url;

pub(crate) use forward_endpoint::{Forwarder, forward};
