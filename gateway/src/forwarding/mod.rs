//! Forwarding of every request not answered by the gateway itself to navigator, unchanged.

mod forward_endpoint;
mod header_filter;
mod navigator_url;

pub(crate) use forward_endpoint::{Forwarder, forward};
