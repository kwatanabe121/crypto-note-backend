use std::sync::Arc;

use async_trait::async_trait;
use chrono::TimeDelta;
use uuid::Uuid;
use webauthn_rs::prelude::{
    CredentialID, DiscoverableAuthentication, DiscoverableKey, RequestChallengeResponse,
};
use webauthn_rs_proto::ResidentKeyRequirement;

use crate::{
    usecase::{
        error::{ApplicationError, Result, UsecaseError, ValidationError, VerificationError},
        port::{
            persistence::{
                authentication::{
                    passkey_repository::{PasskeyCredData, PasskeyRepository},
                    user_master_key_repository::TransactionalUserMasterKeyRepository,
                    user_repository::{
                        TransactionalUserRepository, UserIdentifierOption, UserRepository,
                    },
                    user_session_repository::{UserSessionRepository, UserSessionToken},
                    webauthn_request_repository::{
                        WEBAUTHN_TOKEN_SIZE_IN_BYTE, WebAuthnRequestRepository,
                        WebAuthnRequestToken,
                    },
                },
                dto::webauthn_request::WebAuthnRequest,
                repository_interface::{
                    HasAllRepository, HasNonTransactionalRepository, HasPasskeyRepository,
                    HasTransactionalUserMasterKeyRepository, HasTransactionalUserRepository,
                    HasUserRepository, HasUserSessionRepository, HasWebAuthnRequestRepository,
                },
                transaction_runner::TransactionRunner,
            },
            service::{
                authentication_service::AuthenticationServiceInterface,
                mail_service::MailServiceInterface, webauthn_service::WebAuthnServiceInterface,
            },
        },
        segments::webauthn_request::{
            AUTHENTICATION_INITIAL_STATUS, AuthenticationStatus, REGISTRATION_INITIAL_STATUS,
            RegistrationStatus, SIGNUP_INITIAL_STATUS, SignupStatus, WebAuthnRequestKindAndStatus,
        },
        service::dto::{
            user_session::SessionInfo,
            webauthn_request::{
                AuthenticatePasskeyRegistrationRequest, AuthenticatePasskeyRegistrationResponse,
                FinishAuthenticationRequest, FinishPasskeyRegistrationRequest, FinishSignupRequest,
                PasskeyRegistrationCompleteState, PasskeyRegistrationRequestState,
                PasskeyRegistrationWaitingAuthenticationState, SignupCompleteState,
                SignupWaitingAuthenticationState, VerifyEmailRequest, VerifyEmailResponse,
            },
        },
    },
    utility::rand::{generate_random_bytes, generate_uuid},
};

#[derive(Clone)]
pub struct AuthenticationService<R, TR, M, W> {
    repository: R,
    transaction: TR,
    mail: M,
    webauthn: Arc<W>,
}

impl<R, TR, M, W> AuthenticationService<R, TR, M, W> {
    pub fn new(repository: R, mail: M, transaction: TR, webauthn: Arc<W>) -> Self {
        Self {
            repository,
            mail,
            transaction,
            webauthn,
        }
    }
}

#[async_trait]
impl<R, TR, M, W> AuthenticationServiceInterface for AuthenticationService<R, TR, M, W>
where
    R: HasNonTransactionalRepository + Send + Sync,
    TR: TransactionRunner + Send + Sync,
    for<'a> TR::R<'a>: HasAllRepository + Send + Sync,
    M: MailServiceInterface + Send + Sync,
    W: WebAuthnServiceInterface + Send + Sync + 'static,
{
    async fn is_user_identifier_available(
        &mut self,
        user_info: UserIdentifierOption,
    ) -> Result<bool> {
        self.repository
            .user()
            .is_user_identifier_available(user_info)
            .await
    }

    async fn start_signup(&mut self, email: String) -> Result<()> {
        // 既存ユーザのメールアドレスと重複していないか確認
        let is_email_available = self
            .repository
            .user()
            .is_user_identifier_available(UserIdentifierOption::Email(email.clone()))
            .await?;
        if !is_email_available {
            self.mail.send_login_guide(email.clone()).await?;
            return Ok(());
        }

        // トークン発行
        let token = generate_random_bytes(WEBAUTHN_TOKEN_SIZE_IN_BYTE)
            .map_err(|_| UsecaseError::InternalServerError)?;

        // DB登録
        self.repository
            .webauthn_request()
            .create_request(
                token.clone(),
                SIGNUP_INITIAL_STATUS,
                email.clone().into_bytes(),
                TimeDelta::weeks(1),
            )
            .await?;

        // メール送信
        self.mail.send_signup_mail(email, &token).await?;

        Ok(())
    }

    async fn get_signup_email(&mut self, token: WebAuthnRequestToken) -> Result<String> {
        // リクエストを検索
        let WebAuthnRequest {
            id: _id,
            token: _token,
            kind_and_status,
            state,
            ..
        } = self
            .repository
            .webauthn_request()
            .get_valid_request_by_token(token)
            .await?;

        // トークンはサインアップリクエストかつメール認証待ちステータスである必要がある
        if kind_and_status
            != WebAuthnRequestKindAndStatus::Singup(SignupStatus::WaitingEmailVerification)
        {
            return Err(UsecaseError::Application(
                ApplicationError::InconsistentData,
            ));
        }

        // メールアドレス抽出
        let Ok(email) = String::from_utf8(state) else {
            return Err(UsecaseError::InternalServerError);
        };

        Ok(email)
    }

    async fn verify_email(&mut self, req: VerifyEmailRequest) -> Result<VerifyEmailResponse> {
        let VerifyEmailRequest { token, email } = req;
        let webauthn = self.webauthn.clone();

        let challenge = self
            .transaction
            .run(|repository| {
                Box::pin(async move {
                    // メール、ユーザ名重複チェック
                    let is_email_available = repository
                        .user()
                        .is_user_identifier_available(UserIdentifierOption::Email(email.clone()))
                        .await?;
                    if !is_email_available {
                        return Err(UsecaseError::Validation(ValidationError::UserAlreadyExists));
                    }

                    // リクエストの検索、メールアドレス抽出、チェック
                    let WebAuthnRequest {
                        id: _id,
                        token: _token,
                        kind_and_status,
                        state,
                        ..
                    } = repository
                        .webauthn_request()
                        .get_valid_request_by_token(token.clone())
                        .await?;

                    // トークンはサインアップリクエストかつメール認証待ちステータスである必要がある
                    if kind_and_status
                        != WebAuthnRequestKindAndStatus::Singup(
                            SignupStatus::WaitingEmailVerification,
                        )
                    {
                        return Err(UsecaseError::Application(
                            ApplicationError::InconsistentData,
                        ));
                    }

                    // メールアドレス抽出
                    let Ok(state_email) = String::from_utf8(state) else {
                        return Err(UsecaseError::InternalServerError);
                    };
                    if email != state_email {
                        return Err(UsecaseError::Validation(ValidationError::EmailUnmatched));
                    }

                    // 仮ユーザIDとチャレンジ発行
                    let user_id = generate_uuid();
                    let (mut challenge, passkey_registration) = webauthn
                        .start_passkey_registration(user_id, &email.clone(), &email.clone(), None)
                        .map_err(|_| UsecaseError::InternalServerError)?;

                    // discoverable credentialを必須にする
                    challenge.public_key.authenticator_selection = challenge
                        .public_key
                        .authenticator_selection
                        .map(|mut selection| {
                            selection.resident_key = Some(ResidentKeyRequirement::Required);
                            selection.require_resident_key = true;
                            selection
                        });

                    // ステータスとステートを更新
                    let state = serde_json::to_string(&SignupWaitingAuthenticationState {
                        user_id,
                        email,
                        passkey_registration,
                    })
                    .map_err(|_| UsecaseError::InternalServerError)?;
                    let state = Vec::<u8>::from(state);

                    repository
                        .webauthn_request()
                        .update_request(
                            token,
                            Some(WebAuthnRequestKindAndStatus::Singup(
                                SignupStatus::WaitingAuthentication,
                            )),
                            Some(state),
                        )
                        .await?;

                    Ok(challenge)
                })
            })
            .await?;

        Ok(challenge)
    }

    async fn finish_signup(&mut self, req: FinishSignupRequest) -> Result<UserSessionToken> {
        let webauthn = self.webauthn.clone();

        let token = self
            .transaction
            .run(|repository| {
                Box::pin(async move {
                    let FinishSignupRequest {
                        token: request_token,
                        reg,
                        key_wrap,
                        encrypted_passkey_name,
                    } = req;

                    // リクエストを検索
                    let WebAuthnRequest {
                        kind_and_status,
                        state,
                        ..
                    } = repository
                        .webauthn_request()
                        .get_valid_request_by_token(request_token.clone())
                        .await?;

                    // トークンはサインアップリクエストかつユーザ認証待ちステータスである必要がある
                    if kind_and_status
                        != WebAuthnRequestKindAndStatus::Singup(SignupStatus::WaitingAuthentication)
                    {
                        return Err(UsecaseError::Application(
                            ApplicationError::InconsistentData,
                        ));
                    }

                    // 状態からデシリアライズ
                    let SignupWaitingAuthenticationState {
                        user_id,
                        email,
                        passkey_registration,
                    } = serde_json::from_slice::<SignupWaitingAuthenticationState>(&state)
                        .map_err(|_| {
                            UsecaseError::Application(ApplicationError::InconsistentData)
                        })?;

                    // チャレンジ検証
                    let verified_passkey = webauthn
                        .finish_passkey_registration(&reg, &passkey_registration)
                        .map_err(|_| {
                            UsecaseError::Verification(
                                VerificationError::ChallengeVerificationFailed,
                            )
                        })?;

                    // ID発行
                    let user_master_key_id = generate_uuid();

                    // パスキー登録
                    let passkey = repository
                        .passkey()
                        .create_passkey(
                            user_id,
                            encrypted_passkey_name,
                            user_master_key_id,
                            verified_passkey,
                        )
                        .await?;

                    // ユーザマスターキー登録
                    let (user_master_key, user_master_key_wrap) = repository
                        .trn_user_master_key()
                        .create_user_master_key(user_master_key_id, user_id, passkey.id, key_wrap)
                        .await?;

                    // ユーザ登録
                    let user = repository
                        .trn_user()
                        .create_user(user_id, email, user_master_key_id)
                        .await?;

                    // セッション発行
                    let session_token = repository
                        .user_session()
                        .issue_session(passkey.id, TimeDelta::hours(24))
                        .await?;

                    // リクエストを完了状態に遷移
                    let state = serde_json::to_string(&SignupCompleteState {
                        user_id: user.id,
                        passkey_id: passkey.id,
                        user_master_key_id: user_master_key.id,
                        user_master_key_wrap_id: user_master_key_wrap.id,
                    })
                    .map(Vec::from)
                    .map_err(|_| UsecaseError::InternalServerError)?;
                    repository
                        .webauthn_request()
                        .update_request(
                            request_token,
                            Some(WebAuthnRequestKindAndStatus::Singup(
                                SignupStatus::Completed,
                            )),
                            Some(state),
                        )
                        .await?;

                    Ok(session_token)
                })
            })
            .await?;

        Ok(token)
    }

    async fn start_authentication(
        &mut self,
    ) -> Result<(WebAuthnRequestToken, RequestChallengeResponse)> {
        let webauthn = self.webauthn.clone();

        let response =
            self.transaction
                .run(|repository| {
                    Box::pin(async move {
                        // チャレンジ発行
                        let (mut response, auth_state) = webauthn
                            .start_discoverable_authentication()
                            .map_err(|_| UsecaseError::InternalServerError)?;

                        // mediationを削除
                        response.mediation = None;

                        // トークン発行
                        let token = generate_random_bytes(WEBAUTHN_TOKEN_SIZE_IN_BYTE)
                            .map_err(|_| UsecaseError::InternalServerError)?;

                        // 登録
                        let state = serde_json::to_string(&auth_state)
                            .map_err(|_| UsecaseError::InternalServerError)?
                            .into_bytes();

                        repository
                            .webauthn_request()
                            .create_request(
                                token.clone(),
                                AUTHENTICATION_INITIAL_STATUS,
                                state,
                                TimeDelta::minutes(15),
                            )
                            .await?;

                        Ok((token, response))
                    })
                })
                .await?;

        Ok(response)
    }

    async fn finish_authentication(
        &mut self,
        req: FinishAuthenticationRequest,
    ) -> Result<UserSessionToken> {
        let FinishAuthenticationRequest { token, reg } = req;
        let webauthn = self.webauthn.clone();

        let session_token = self
            .transaction
            .run(|repository| {
                Box::pin(async move {
                    // リクエスト情報取得
                    let webauthn_request = repository
                        .webauthn_request()
                        .get_valid_request_by_token(token.clone())
                        .await?;

                    if webauthn_request.kind_and_status
                        != WebAuthnRequestKindAndStatus::Authentication(
                            AuthenticationStatus::Waiting,
                        )
                    {
                        return Err(UsecaseError::Application(
                            ApplicationError::InconsistentData,
                        ));
                    }

                    let discoverable_authentication = serde_json::from_slice::<
                        DiscoverableAuthentication,
                    >(&webauthn_request.state)
                    .map_err(|_| UsecaseError::Application(ApplicationError::InconsistentData))?;

                    // regからユーザ情報とパスキー情報を抽出し、DB検索
                    let (user_id, cred_id) = webauthn
                        .identify_discoverable_authentication(&reg)
                        .map_err(|_| {
                            UsecaseError::Verification(
                                VerificationError::ChallengeVerificationFailed,
                            )
                        })?;
                    let passkey = repository
                        .passkey()
                        .get_active_by_credential_id_and_user_id(cred_id, user_id)
                        .await?;

                    // 署名検証
                    let result = webauthn
                        .finish_discoverable_authentication(
                            &reg,
                            discoverable_authentication,
                            &[DiscoverableKey::from(passkey.cred_data)],
                        )
                        .map_err(|_| {
                            UsecaseError::Verification(
                                VerificationError::ChallengeVerificationFailed,
                            )
                        })?;

                    if !result.user_verified() {
                        return Err(UsecaseError::Verification(
                            VerificationError::ChallengeVerificationFailed,
                        ));
                    }

                    // パスキー更新
                    let passkey = repository.passkey().update_credential(&result).await?;

                    // セッション発行
                    let session_token = repository
                        .user_session()
                        .issue_session(passkey.id, TimeDelta::hours(24))
                        .await?;

                    // リクエスト更新
                    repository
                        .webauthn_request()
                        .update_request(
                            token,
                            Some(WebAuthnRequestKindAndStatus::Authentication(
                                AuthenticationStatus::Completed,
                            )),
                            None,
                        )
                        .await?;

                    Ok(session_token)
                })
            })
            .await?;

        Ok(session_token)
    }

    async fn get_session_info(&mut self, session_token: UserSessionToken) -> Result<SessionInfo> {
        self.repository
            .user_session()
            .confirm_session(session_token)
            .await
    }

    async fn revoke_session(&mut self, session_token: UserSessionToken) -> Result<()> {
        self.repository
            .user_session()
            .revoke_session(session_token)
            .await
    }

    async fn start_passkey_registration(
        &mut self,
        user_id: Uuid,
    ) -> Result<(WebAuthnRequestToken, RequestChallengeResponse)> {
        let webauthn = self.webauthn.clone();

        let response = self
            .transaction
            .run(|repository| {
                Box::pin(async move {
                    // ユーザのパスキー取得
                    let user = repository
                        .user()
                        .get_user_auth_data(UserIdentifierOption::UserId(user_id))
                        .await?;
                    let creds = user
                        .passkeys
                        .into_iter()
                        .filter_map(|passkey| match passkey.revoked_at {
                            None => Some(passkey.cred_data),
                            Some(_) => None,
                        })
                        .collect::<Vec<PasskeyCredData>>();

                    // チャレンジ発行
                    let (mut response, passkey_authentication) = webauthn
                        .start_passkey_authentication(&creds)
                        .map_err(|_| UsecaseError::InternalServerError)?;

                    // mediationを削除
                    response.mediation = None;

                    // トークン発行
                    let token = generate_random_bytes(WEBAUTHN_TOKEN_SIZE_IN_BYTE)
                        .map_err(|_| UsecaseError::InternalServerError)?;

                    // 登録
                    let state =
                        serde_json::to_string(&PasskeyRegistrationWaitingAuthenticationState {
                            user_id,
                            email: user.email,
                            passkey_authentication,
                        })
                        .map_err(|_| UsecaseError::InternalServerError)?
                        .into_bytes();

                    repository
                        .webauthn_request()
                        .create_request(
                            token.clone(),
                            REGISTRATION_INITIAL_STATUS,
                            state,
                            TimeDelta::minutes(15),
                        )
                        .await?;

                    Ok((token, response))
                })
            })
            .await?;

        Ok(response)
    }

    async fn authenticate_passkey_registration(
        &mut self,
        req: AuthenticatePasskeyRegistrationRequest,
    ) -> Result<AuthenticatePasskeyRegistrationResponse> {
        let webauthn = self.webauthn.clone();

        let challenge = self
            .transaction
            .run(|repository| {
                Box::pin(async move {
                    // リクエストを検索
                    let WebAuthnRequest {
                        kind_and_status,
                        state,
                        ..
                    } = repository
                        .webauthn_request()
                        .get_valid_request_by_token(req.token.clone())
                        .await?;

                    // トークンは登録リクエストかつ認証待ちステータスである必要がある
                    if kind_and_status
                        != WebAuthnRequestKindAndStatus::Registration(
                            RegistrationStatus::WaitingAuthentication,
                        )
                    {
                        return Err(UsecaseError::Application(
                            ApplicationError::InconsistentData,
                        ));
                    }

                    // 状態からデシリアライズ
                    let PasskeyRegistrationWaitingAuthenticationState {
                        user_id,
                        email,
                        passkey_authentication,
                    } = serde_json::from_slice::<PasskeyRegistrationWaitingAuthenticationState>(
                        &state,
                    )
                    .map_err(|_| UsecaseError::Application(ApplicationError::InconsistentData))?;

                    // 認証
                    let auth_result = webauthn
                        .finish_passkey_authentication(&req.reg, &passkey_authentication)
                        .map_err(|_| {
                            UsecaseError::Verification(
                                VerificationError::ChallengeVerificationFailed,
                            )
                        })?;

                    if !auth_result.user_verified() {
                        return Err(UsecaseError::Verification(
                            VerificationError::ChallengeVerificationFailed,
                        ));
                    }

                    // パスキー更新
                    let _passkey = repository.passkey().update_credential(&auth_result).await?;

                    // チャレンジ発行
                    let exlucde_credentials = repository
                        .user()
                        .get_user_auth_data(UserIdentifierOption::UserId(user_id))
                        .await?
                        .passkeys
                        .into_iter()
                        .map(|passkey| passkey.cred_data.cred_id().clone())
                        .collect::<Vec<CredentialID>>();
                    let (mut challenge, passkey_registration) = webauthn
                        .start_passkey_registration(
                            user_id,
                            &email,
                            &email,
                            Some(exlucde_credentials),
                        )
                        .map_err(|_| UsecaseError::InternalServerError)?;

                    // ステート定義
                    let state = serde_json::to_string(&PasskeyRegistrationRequestState {
                        user_id,
                        email: email.clone(),
                        passkey_registration,
                    })
                    .map_err(|_| UsecaseError::InternalServerError)?
                    .into_bytes();

                    // WebAuthnリクエストをDBに登録
                    repository
                        .webauthn_request()
                        .update_request(
                            req.token.clone(),
                            Some(WebAuthnRequestKindAndStatus::Registration(
                                RegistrationStatus::WaitingRegistration,
                            )),
                            Some(state),
                        )
                        .await?;

                    // discoverable credentialを必須にする
                    challenge.public_key.authenticator_selection = challenge
                        .public_key
                        .authenticator_selection
                        .map(|mut selection| {
                            selection.resident_key = Some(ResidentKeyRequirement::Required);
                            selection.require_resident_key = true;
                            selection
                        });

                    Ok(challenge)
                })
            })
            .await?;

        Ok(challenge)
    }

    async fn finish_passkey_registration(
        &mut self,
        req: FinishPasskeyRegistrationRequest,
    ) -> Result<UserSessionToken> {
        let webauthn = self.webauthn.clone();

        let token = self
            .transaction
            .run(|repository| {
                Box::pin(async move {
                    let FinishPasskeyRegistrationRequest {
                        token: request_token,
                        reg,
                        user_master_key_id,
                        key_wrap,
                        encrypted_passkey_name,
                    } = req;

                    // リクエストを検索
                    let WebAuthnRequest {
                        kind_and_status,
                        state,
                        ..
                    } = repository
                        .webauthn_request()
                        .get_valid_request_by_token(request_token.clone())
                        .await?;

                    // トークンは登録リクエストかつ認証待ちステータスである必要がある
                    if kind_and_status
                        != WebAuthnRequestKindAndStatus::Registration(
                            RegistrationStatus::WaitingRegistration,
                        )
                    {
                        return Err(UsecaseError::Application(
                            ApplicationError::InconsistentData,
                        ));
                    }

                    // 状態からデシリアライズ
                    let PasskeyRegistrationRequestState {
                        user_id,
                        email: _email,
                        passkey_registration,
                    } = serde_json::from_slice::<PasskeyRegistrationRequestState>(&state).map_err(
                        |_| UsecaseError::Application(ApplicationError::InconsistentData),
                    )?;

                    // チャレンジ検証
                    let verified_passkey = webauthn
                        .finish_passkey_registration(&reg, &passkey_registration)
                        .map_err(|_| {
                            UsecaseError::Verification(
                                VerificationError::ChallengeVerificationFailed,
                            )
                        })?;

                    // パスキー登録
                    let passkey = repository
                        .passkey()
                        .create_passkey(
                            user_id,
                            encrypted_passkey_name,
                            user_master_key_id,
                            verified_passkey,
                        )
                        .await?;

                    // ユーザマスターキー登録
                    let user_master_key_wrap = repository
                        .trn_user_master_key()
                        .add_user_master_key_wrap(user_master_key_id, passkey.id, key_wrap)
                        .await?;

                    // セッション発行
                    let session_token = repository
                        .user_session()
                        .issue_session(passkey.id, TimeDelta::hours(24))
                        .await?;

                    // リクエストを完了状態に遷移
                    let state = serde_json::to_string(&PasskeyRegistrationCompleteState {
                        user_id,
                        passkey_id: passkey.id,
                        user_master_key_id,
                        user_master_key_wrap_id: user_master_key_wrap.id,
                    })
                    .map(Vec::from)
                    .map_err(|_| UsecaseError::InternalServerError)?;
                    repository
                        .webauthn_request()
                        .update_request(
                            request_token,
                            Some(WebAuthnRequestKindAndStatus::Registration(
                                RegistrationStatus::Completed,
                            )),
                            Some(state),
                        )
                        .await?;

                    Ok(session_token)
                })
            })
            .await?;

        Ok(token)
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod test_data;
