mod liveness_endpoint;
mod readiness_endpoint;

pub(crate) use liveness_endpoint::get_liveness;
pub(crate) use readiness_endpoint::get_readiness;
