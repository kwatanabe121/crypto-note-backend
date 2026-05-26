use chrono::{DateTime, Utc};

pub mod notes;
pub mod users;

/// 時刻の型
pub type AppDateTime = DateTime<Utc>;
