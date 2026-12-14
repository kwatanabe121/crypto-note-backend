use serde::Serialize;
use webauthn_rs_proto::CreationChallengeResponse;

#[derive(Serialize)]
pub struct StartPasskeyRegistrationResponseParameter {
    pub token: String,

    #[serde(rename = "creationChallengeResponse")]
    pub creation_challenge_response: CreationChallengeResponse,
}
