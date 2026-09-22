use uuid::Uuid;

#[derive(Debug, toasty::Model)]
#[table = "webauthn_requests"]
pub struct WebAuthnRequestsRecord {
    #[key]
    #[auto]
    pub id: Uuid,

    #[unique]
    #[index]
    token_hash: Vec<u8>,

    #[column(type = varchar(256))]
    pub kind: String,

    #[column(type = varchar(256))]
    pub status: String,

    pub state: Vec<u8>,

    pub expires_at: jiff::Timestamp,

    #[auto]
    pub created_at: jiff::Timestamp,

    #[auto]
    pub updated_at: jiff::Timestamp,
}
