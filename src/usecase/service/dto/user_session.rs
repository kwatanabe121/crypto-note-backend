use serde::Serialize;
use uuid::Uuid;

use crate::usecase::port::persistence::dto::ByteArray;

#[derive(Debug, Clone, Serialize)]
pub struct SessionInfo {
    pub session_token_hash: ByteArray,
    pub user_id: Uuid,
    pub passkey_id: Uuid,
    pub passkey_cred_id: ByteArray,
}
