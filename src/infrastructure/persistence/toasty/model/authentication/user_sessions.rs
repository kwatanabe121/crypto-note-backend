use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::authentication::passkeys::PasskeysRecord;

#[derive(Debug, Clone, toasty::Model)]
#[table = "user_sessions"]
pub struct UserSessionsRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[index]
    passkey_id: Uuid,

    #[unique]
    #[index]
    pub token_hash: Vec<u8>,

    #[auto]
    created_at: jiff::Timestamp,

    pub expires_at: jiff::Timestamp,

    #[default(None)]
    pub revoked_at: Option<jiff::Timestamp>,

    #[default(None)]
    last_seen_at: Option<jiff::Timestamp>,

    // relations
    #[belongs_to(key = passkey_id, references = id)]
    passkey: toasty::Deferred<PasskeysRecord>,
}
