use chrono::{DateTime, Utc};

pub mod passkey_dto;
pub mod user_dto;
pub mod user_master_key_dto;
pub mod webauthn_request;

pub type AppDateTime = DateTime<Utc>;
pub type ByteArray = Vec<u8>;
