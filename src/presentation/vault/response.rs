use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize)]
pub struct PostRequestChallengeResponseParameter {
    #[serde(rename = "challengeId")]
    pub challenge_id: Uuid,

    #[serde(rename = "challengeBase64")]
    pub challenge_base64: String,
}
