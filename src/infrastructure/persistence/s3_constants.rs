#[cfg(debug_assertions)]
pub const CONTENT_PAYLOAD_BUCKET: &'static str = "minobox-dev-content-payloads";

#[cfg(not(debug_assertions))]
pub const CONTENT_PAYLOAD_BUCKET: &'static str = "minobox-prod-content-payloads";
