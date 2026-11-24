use std::sync::LazyLock;

pub static CONTENT_PAYLOAD_BUCKET: LazyLock<String> = LazyLock::new(|| {
    std::env::var("CONTENT_PAYLOAD_BUCKET").expect("CONTENT_PAYLOAD_BUCKET not set")
});

#[cfg(not(test))]
pub fn content_payload_bucket() -> &'static str {
    CONTENT_PAYLOAD_BUCKET.as_str()
}

#[cfg(test)]
pub fn content_payload_bucket() -> &'static str {
    "minobox-dev-content-payloads"
}
