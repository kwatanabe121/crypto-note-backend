use serde::Serialize;
use webauthn_rs_proto::RequestChallengeResponse;

#[derive(Serialize)]
pub struct StartPasskeyRegistrationResponseParameter {
    pub token: String,

    #[serde(rename = "requestChallengeResponse")]
    pub request_challenge_response: RequestChallengeResponse,
}
