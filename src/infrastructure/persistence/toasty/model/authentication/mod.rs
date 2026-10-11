use crate::usecase::port::persistence::dto::AppDateTime;

pub mod passkeys;
pub mod user_master_key_wraps;
pub mod user_master_keys;
pub mod user_sessions;
pub mod users;
pub mod webauthn_requests;

pub fn jiff_to_chrono(timestamp: &jiff::Timestamp) -> AppDateTime {
    let nanos = timestamp.as_nanosecond();
    AppDateTime::from_timestamp(
        nanos.div_euclid(1_000_000_000) as i64,
        nanos.rem_euclid(1_000_000_000) as u32,
    )
    .unwrap()
}

pub fn chrono_to_jiff(datetime: &AppDateTime) -> jiff::Timestamp {
    jiff::Timestamp::new(
        datetime.timestamp(),
        datetime.timestamp_subsec_nanos() as i32,
    )
    .unwrap()
}
