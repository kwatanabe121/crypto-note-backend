use serde::Serialize;
use webauthn_rs_proto::{CreationChallengeResponse, RequestChallengeResponse};

#[derive(Serialize)]
pub struct StartPasskeyRegistrationResponseParameter {
    pub token: String,

    #[serde(rename = "requestChallengeResponse")]
    pub request_challenge_response: RequestChallengeResponse,
}

#[derive(Serialize)]
pub struct AuthenticatePasskeyRegistrationResponseParameter {
    pub token: String,

    #[serde(rename = "creationChallengeResponse")]
    pub creation_challenge_response: CreationChallengeResponse,
}
