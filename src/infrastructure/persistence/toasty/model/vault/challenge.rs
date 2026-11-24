use uuid::Uuid;

#[derive(Debug, Clone, toasty::Model)]
#[table = "challenges"]
pub struct ChallengesRecord {
    #[key]
    #[auto]
    pub id: Uuid,

    pub challenge: Vec<u8>,

    #[auto]
    pub created_at: jiff::Timestamp,

    pub expires_at: jiff::Timestamp,

    #[default(None)]
    pub revoked_at: Option<jiff::Timestamp>,
}
