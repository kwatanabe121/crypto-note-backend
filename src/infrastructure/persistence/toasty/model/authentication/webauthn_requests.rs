use uuid::Uuid;

#[derive(Debug, toasty::Model)]
#[table = "webauthn_requests"]
pub struct WebauthnRequestsRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[column(type = varchar(256))]
    kind: String,

    #[column(type = varchar(256))]
    status: String,

    state: Vec<u8>,

    expires_at: jiff::Timestamp,

    #[auto]
    created_at: jiff::Timestamp,
}
