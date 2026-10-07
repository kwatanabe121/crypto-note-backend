use std::sync::{Arc, Mutex};

use chrono::Utc;
use uuid::Uuid;
use webauthn_rs::prelude::{
    AuthenticationResult, CreationChallengeResponse, PasskeyAuthentication, PasskeyRegistration,
    PublicKeyCredential, RegisterPublicKeyCredential, RequestChallengeResponse, WebauthnError,
};

use crate::{
    usecase::{
        error::{ApplicationError, DbError, UsecaseError, ValidationError, VerificationError},
        port::{
            persistence::{
                authentication::{
                    user_repository::UserIdentifierOption,
                    user_session_repository::USER_SESSION_TOKEN_SIZE_IN_BYTE,
                    webauthn_request_repository::WEBAUTHN_TOKEN_SIZE_IN_BYTE,
                },
                dto::{
                    passkey_dto::Passkey,
                    user_dto::{User, UserAuthData},
                    user_master_key_dto::{UserMasterKey, UserMasterKeyWrap},
                    webauthn_request::WebAuthnRequest,
                },
            },
            service::{
                authentication_service::AuthenticationServiceInterface,
                mail_service::MockMailServiceInterface,
                webauthn_service::MockWebAuthnServiceInterface,
            },
        },
        segments::webauthn_request::{
            AuthenticationStatus, RegistrationStatus, SignupStatus, WebAuthnRequestKindAndStatus,
        },
        service::{
            authentication_service::{
                AuthenticationService,
                mock_repository::MockRepository,
                test_data::{
                    TEST_CREATION_CHALLENGE_RESPONSE, TEST_PASSKEY, TEST_PASSKEY_AUTHENTICATION,
                    TEST_PASSKEY_REGISTRATION, TEST_PUBLIC_KEY_CREDENTIAL,
                    TEST_REQUEST_CHALLENGE_RESPONSE, TEST_SIGNUP_WAITING_AUTHENTICATION_STATE,
                },
                test_transaction_runner::TestTransactionRunner,
            },
            dto::webauthn_request::{
                FinishAuthenticationRequest, FinishSignupRequest, SignupCompleteState,
                SignupWaitingAuthenticationState, VerifyEmailRequest,
            },
        },
    },
    utility::rand::generate_random_bytes,
};

#[test]
fn normal_is_user_identifier_available() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        auth_service
            .repository
            .user
            .expect_is_user_identifier_available()
            .once()
            .returning(|_| Ok(true));

        let is_email_available = auth_service
            .is_user_identifier_available(UserIdentifierOption::Email("test@test.com".to_string()))
            .await
            .unwrap();
        assert!(is_email_available);
    });
}

#[test]
fn is_user_identifier_available_query_failed_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        auth_service
            .repository
            .user
            .expect_is_user_identifier_available()
            .once()
            .returning(|_| Err(UsecaseError::Db(DbError::QueryFailed)));

        let is_query_failed = auth_service
            .is_user_identifier_available(UserIdentifierOption::Email("test@test.com".to_string()))
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn is_user_identifier_available_duplicate_email_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        auth_service
            .repository
            .user
            .expect_is_user_identifier_available()
            .once()
            .returning(|_| Ok(false));

        let is_email_available = auth_service
            .is_user_identifier_available(UserIdentifierOption::Email("test@test.com".to_string()))
            .await
            .unwrap();
        assert!(!is_email_available);
    });
}

#[test]
fn normal_start_signup() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        // 引数のバリデーション etc.
        let token = Arc::new(Mutex::new((None::<Vec<u8>>, None::<Vec<u8>>)));
        let email = Arc::new(Mutex::new((None::<String>, None::<String>)));
        let repository_token = token.clone();
        let repository_email = email.clone();

        auth_service
            .repository
            .user
            .expect_is_user_identifier_available()
            .once()
            .returning(|_| Ok(true));

        auth_service
            .repository
            .webauthn_request
            .expect_create_request()
            .returning(move |token, status, email, valid_duration| {
                assert_eq!(token.len(), WEBAUTHN_TOKEN_SIZE_IN_BYTE);
                assert_eq!(
                    status,
                    WebAuthnRequestKindAndStatus::Singup(SignupStatus::WaitingEmailVerification)
                );
                assert!(
                    String::from_utf8(email.clone()).is_ok(),
                    "state cannot be parsed as String"
                );
                assert!(
                    valid_duration > chrono::Duration::zero(),
                    "valid_dration must be positive"
                );
                repository_token.lock().unwrap().0 = Some(token);
                repository_email.lock().unwrap().0 = Some(String::from_utf8(email).unwrap());
                Ok(())
            });

        let mail_token = token.clone();
        let mail_email = email.clone();
        auth_service
            .mail
            .expect_send_signup_mail()
            .returning(move |email, token| {
                assert_eq!(token.len(), WEBAUTHN_TOKEN_SIZE_IN_BYTE);
                mail_token.lock().unwrap().1 = Some(token.clone());
                mail_email.lock().unwrap().1 = Some(email);
                Ok(())
            });

        // テスト実行
        auth_service
            .start_signup("test@gmail.com".to_string())
            .await
            .unwrap();

        // トークンの整合性
        let token = token.lock().unwrap();
        assert_eq!(*token.0.as_ref().unwrap(), *token.1.as_ref().unwrap());

        // メールアドレスの整合性
        let email = email.lock().unwrap();
        assert_eq!(*email.0.as_ref().unwrap(), *email.1.as_ref().unwrap());
    });
}

#[test]
fn start_signup_query_failed() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        // メールアドレス重複チェックのクエリ失敗ケース
        auth_service
            .repository
            .user
            .expect_is_user_identifier_available()
            .once()
            .returning(|_| Err(UsecaseError::Db(DbError::QueryFailed)));

        // 実行
        let is_query_failed = auth_service
            .start_signup("test@test.com".to_string())
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn start_signup_duplicate_user_email() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        // メールアドレス重複ケース
        auth_service
            .repository
            .user
            .expect_is_user_identifier_available()
            .once()
            .returning(|_| Ok(false));

        auth_service
            .mail
            .expect_send_login_guide()
            .once()
            .returning(|_| Ok(()));

        // 実行
        auth_service
            .start_signup("test@test.com".to_string())
            .await
            .unwrap();
    });
}

#[test]
fn start_signup_request_creation_failed() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        auth_service
            .repository
            .user
            .expect_is_user_identifier_available()
            .once()
            .returning(|_| Ok(true));

        // リポジトリ側のエラーケース
        auth_service
            .repository
            .webauthn_request
            .expect_create_request()
            .once()
            .returning(|_, _, _, _| Err(UsecaseError::Db(DbError::ConnectionFailed)));

        let is_connection_failed_error = auth_service
            .start_signup("test@test.com".to_string())
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::ConnectionFailed));
        assert!(is_connection_failed_error);
    });
}

#[test]
fn start_signup_mail_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        // メール側のエラーケース
        auth_service
            .repository
            .user
            .expect_is_user_identifier_available()
            .once()
            .returning(|_| Ok(true));

        auth_service
            .repository
            .webauthn_request
            .expect_create_request()
            .once()
            .returning(|_, _, _, _| Ok(()));

        auth_service
            .mail
            .expect_send_signup_mail()
            .returning(|_, _| Err(UsecaseError::InternalServerError));

        let is_internal_server_error = auth_service
            .start_signup("test@test.com".to_string())
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    });
}

#[test]
fn start_signup_login_mail_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        // メール側のエラーケース
        auth_service
            .repository
            .user
            .expect_is_user_identifier_available()
            .once()
            .returning(|_| Ok(false));

        auth_service
            .mail
            .expect_send_login_guide()
            .returning(|_| Err(UsecaseError::InternalServerError));

        let is_internal_server_error = auth_service
            .start_signup("test@test.com".to_string())
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    });
}

#[test]
fn normal_get_signup_email() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        auth_service
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Singup(
                        SignupStatus::WaitingEmailVerification,
                    ),
                    state: "test@test.com".as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        let email = auth_service.get_signup_email(Vec::new()).await.unwrap();
        assert_eq!(email, "test@test.com".to_string());
    });
}

#[test]
fn get_signup_email_query_failed() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        // リポジトリエラー
        auth_service
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|_| Err(UsecaseError::Db(DbError::ConnectionFailed)));

        let is_connection_failed_error = auth_service
            .get_signup_email(Vec::new())
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::ConnectionFailed));
        assert!(is_connection_failed_error);
    });
}

#[test]
fn get_signup_email_inconsistent_status_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        // ステータス不整合
        auth_service
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Registration(
                        RegistrationStatus::Completed,
                    ), // 種別/ステータスがサインアップ/メール認証待ちでない
                    state: "test@test.com".as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        let is_inconsistent_error = auth_service
            .get_signup_email(Vec::new())
            .await
            .is_err_and(|err| err == UsecaseError::Application(ApplicationError::InconsistentData));
        assert!(is_inconsistent_error);
    });
}

#[test]
fn get_signup_inconsistent_state_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        // ステート不整合
        auth_service
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Singup(
                        SignupStatus::WaitingEmailVerification,
                    ),
                    state: [255, 255, 255].to_vec(), // utf8文字列にパース不可
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        let is_internal_server_error = auth_service
            .get_signup_email(Vec::new())
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    });
}

#[test]
fn normal_verify_email() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut webauthn = MockWebAuthnServiceInterface::new();
        webauthn
            .expect_start_passkey_registration()
            .once()
            .returning(|_, _, _, _| {
                Ok((
                    serde_json::from_str::<CreationChallengeResponse>(
                        TEST_CREATION_CHALLENGE_RESPONSE,
                    )
                    .unwrap(),
                    serde_json::from_str::<PasskeyRegistration>(TEST_PASSKEY_REGISTRATION).unwrap(),
                ))
            });
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Singup(
                        SignupStatus::WaitingEmailVerification,
                    ),
                    state: "test@test.com".as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_update_request()
            .once()
            .returning(|_token, status, state| {
                assert!(status.is_some_and(|status| status
                    == WebAuthnRequestKindAndStatus::Singup(SignupStatus::WaitingAuthentication)));

                let Some(state) = state else {
                    panic!("state not updated");
                };

                let Ok(state) = serde_json::from_slice::<SignupWaitingAuthenticationState>(&state)
                else {
                    panic!("failed to parse state");
                };

                assert_eq!(state.email, "test@test.com");
                assert_eq!(state.user_name, "user_name");
                assert_eq!(state.display_name, "display name");

                Ok(())
            });

        let _res = auth_service
            .verify_email(VerifyEmailRequest {
                token: Vec::new(),
                email: "test@test.com".to_string(),
                user_name: "user_name".to_string(),
                display_name: "display name".to_string(),
            })
            .await
            .unwrap();
    });
}

#[test]
fn verify_email_query_failed() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = MockWebAuthnServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        // クエリ失敗ケース
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .withf(|user_info| matches!(user_info, UserIdentifierOption::Email(_)))
            .returning(|_| Err(UsecaseError::Db(DbError::QueryFailed)));

        let is_query_failed = auth_service
            .verify_email(VerifyEmailRequest {
                token: Vec::new(),
                email: "test@test.com".to_string(),
                user_name: "user_name".to_string(),
                display_name: "display name".to_string(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);

        // クエリ失敗ケース2
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .withf(|user_info| matches!(user_info, UserIdentifierOption::Email(_)))
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .withf(|user_info| matches!(user_info, UserIdentifierOption::UserName(_)))
            .returning(|_| Err(UsecaseError::Db(DbError::QueryFailed)));

        let is_query_failed = auth_service
            .verify_email(VerifyEmailRequest {
                token: Vec::new(),
                email: "test@test.com".to_string(),
                user_name: "user_name".to_string(),
                display_name: "display name".to_string(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn verify_email_user_email_duplicate() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = MockWebAuthnServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        // メールアドレス重複ケース
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .withf(|user_info| matches!(user_info, UserIdentifierOption::Email(_)))
            .returning(|_| Ok(false));

        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .withf(|user_info| matches!(user_info, UserIdentifierOption::UserName(_)))
            .returning(|_| Ok(true));

        let is_email_duplicate = auth_service
            .verify_email(VerifyEmailRequest {
                token: Vec::new(),
                email: "test@test.com".to_string(),
                user_name: "user_name".to_string(),
                display_name: "display name".to_string(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::Validation(ValidationError::UserAlreadyExists));
        assert!(is_email_duplicate);
    });
}

#[test]
fn verify_email_user_name_duplicate() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = MockWebAuthnServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        // メールアドレスは既存ユーザと重複無し、ユーザ名重複あり
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .withf(|user_info| matches!(user_info, UserIdentifierOption::Email(_)))
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .withf(|user_info| matches!(user_info, UserIdentifierOption::UserName(_)))
            .returning(|_| Ok(false));

        let is_username_duplicate = auth_service
            .verify_email(VerifyEmailRequest {
                token: Vec::new(),
                email: "test@test.com".to_string(),
                user_name: "user_name".to_string(),
                display_name: "display name".to_string(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::Validation(ValidationError::UserAlreadyExists));
        assert!(is_username_duplicate);
    });
}

#[test]
fn verify_email_request_search_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        // リクエスト検索エラー
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|_| Err(UsecaseError::Db(DbError::ConnectionFailed)));
        let is_connection_failed = auth_service
            .verify_email(VerifyEmailRequest {
                token: Vec::new(),
                email: "test@test.com".to_string(),
                user_name: "user_name".to_string(),
                display_name: "display name".to_string(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::ConnectionFailed));
        assert!(is_connection_failed);
    })
}

#[test]
fn verify_email_request_status_inconsistent() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        // リクエストのステータス不整合
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Singup(SignupStatus::Completed),
                    state: "test@test.com".as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });
        let is_inconsistent_data_error = auth_service
            .verify_email(VerifyEmailRequest {
                token: Vec::new(),
                email: "test@test.com".to_string(),
                user_name: "user_name".to_string(),
                display_name: "display name".to_string(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::Application(ApplicationError::InconsistentData));
        assert!(is_inconsistent_data_error);
    })
}

#[test]
fn verify_email_extraction_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        // メールアドレス抽出エラー
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Singup(
                        SignupStatus::WaitingEmailVerification,
                    ),
                    state: [255, 255, 255].to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });
        let is_internal_server_error = auth_service
            .verify_email(VerifyEmailRequest {
                token: Vec::new(),
                email: "test@test.com".to_string(),
                user_name: "user_name".to_string(),
                display_name: "display name".to_string(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    })
}

#[test]
fn verify_email_inconsistent_email_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = Arc::new(MockWebAuthnServiceInterface::new());
        let mut auth_service = AuthenticationService::new(repository, mail, transaction, webauthn);

        // メールアドレス不整合エラー
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Singup(
                        SignupStatus::WaitingEmailVerification,
                    ),
                    state: "test@test.com".as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });
        let is_email_unmatched_error = auth_service
            .verify_email(VerifyEmailRequest {
                token: Vec::new(),
                email: "test2@test.com".to_string(), // メール不整合
                user_name: "user_name".to_string(),
                display_name: "display name".to_string(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::Validation(ValidationError::EmailUnmatched));
        assert!(is_email_unmatched_error);
    });
}

#[test]
fn normal_finish_signup() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut webauthn = MockWebAuthnServiceInterface::new();
        webauthn
            .expect_finish_passkey_registration()
            .once()
            .returning(|_, _| {
                Ok(serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY).unwrap())
            });
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        // 整合性チェック用
        let user_id = Arc::new(Mutex::new((
            None::<Uuid>, // 0: webauthn_requests
            None::<Uuid>, // 1: passkeys
            None::<Uuid>, // 2: user_master_keys
            None::<Uuid>, // 3: users
            None::<Uuid>, // 4: webauthn_requests
        )));
        let user_master_key_id = Arc::new(Mutex::new((
            None::<Uuid>, // 0: passkeys
            None::<Uuid>, // 1: user_master_keys
            None::<Uuid>, // 2: users
            None::<Uuid>, // 3: webauthn_requests
        )));
        let passkey_id = Arc::new(Mutex::new((
            None::<Uuid>, // 0: passkeys
            None::<Uuid>, // 1: user_master_keys
            None::<Uuid>, // 2: user_sessions
            None::<Uuid>, // 3: webauthn_requests
        )));

        // リポジトリ、サービス等の返り値設定
        let user_id_from_db = user_id.clone();
        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(move |token| {
                let SignupWaitingAuthenticationState { user_id, .. } =
                    serde_json::from_str::<SignupWaitingAuthenticationState>(
                        TEST_SIGNUP_WAITING_AUTHENTICATION_STATE,
                    )
                    .unwrap();

                user_id_from_db.lock().unwrap().0 = Some(user_id);
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Singup(
                        SignupStatus::WaitingAuthentication,
                    ),
                    state: TEST_SIGNUP_WAITING_AUTHENTICATION_STATE.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        let user_id_to_passkeys = user_id.clone();
        let user_master_key_id_to_passkeys = user_master_key_id.clone();
        let passkey_id_to_passkeys = passkey_id.clone();
        auth_service
            .transaction
            .repository
            .passkey
            .expect_create_passkey()
            .once()
            .returning(
                move |user_id, encrypted_name, user_master_key_id, cred_data| {
                    let passkey_id = Uuid::now_v7();

                    user_id_to_passkeys.lock().unwrap().1 = Some(user_id);
                    user_master_key_id_to_passkeys.lock().unwrap().0 = Some(user_master_key_id);
                    passkey_id_to_passkeys.lock().unwrap().0 = Some(passkey_id);

                    Ok(Passkey {
                        id: passkey_id,
                        user_id: user_id,
                        encrypted_name,
                        name_encryption_user_master_key_id: user_master_key_id,
                        credential_id: cred_data.cred_id().to_vec(),
                        cred_data,
                        created_at: Utc::now(),
                        last_used_at: None,
                        revoked_at: None,
                    })
                },
            );

        let user_id_to_user_master_keys = user_id.clone();
        let user_master_key_id_to_user_master_keys = user_master_key_id.clone();
        let passkey_id_to_user_master_keys = passkey_id.clone();
        auth_service
            .transaction
            .repository
            .trn_user_master_key
            .expect_create_user_master_key()
            .once()
            .returning(move |user_master_key_id, user_id, passkey_id, key_wrap| {
                user_id_to_user_master_keys.lock().unwrap().2 = Some(user_id);
                user_master_key_id_to_user_master_keys.lock().unwrap().1 = Some(user_master_key_id);
                passkey_id_to_user_master_keys.lock().unwrap().1 = Some(passkey_id);

                Ok((
                    UserMasterKey {
                        id: user_master_key_id,
                        user_id: user_id,
                        created_at: Utc::now(),
                    },
                    UserMasterKeyWrap {
                        id: Uuid::new_v4(),
                        user_master_key_id,
                        source_passkey_id: passkey_id,
                        key_wrap,
                        created_at: Utc::now(),
                        revoked_at: None,
                    },
                ))
            });

        let user_id_to_users = user_id.clone();
        let user_master_key_id_to_users = user_master_key_id.clone();
        auth_service
            .transaction
            .repository
            .trn_user
            .expect_create_user()
            .once()
            .returning(
                move |user_id, email, user_name, display_name, user_master_key_id| {
                    user_id_to_users.lock().unwrap().3 = Some(user_id);
                    user_master_key_id_to_users.lock().unwrap().2 = Some(user_master_key_id);
                    Ok(User {
                        id: user_id,
                        email,
                        name: user_name,
                        display_name,
                        current_user_master_key_id: user_master_key_id,
                        created_at: Utc::now(),
                        updated_at: Utc::now(),
                    })
                },
            );

        let passkey_id_to_user_sessions = passkey_id.clone();
        auth_service
            .transaction
            .repository
            .user_session
            .expect_issue_session()
            .once()
            .returning(move |passkey_id, valid_duration| {
                assert!(valid_duration > chrono::Duration::zero());
                passkey_id_to_user_sessions.lock().unwrap().2 = Some(passkey_id);

                Ok(generate_random_bytes(USER_SESSION_TOKEN_SIZE_IN_BYTE).unwrap())
            });

        let user_id_to_requests = user_id.clone();
        let user_master_key_id_to_requests = user_master_key_id.clone();
        let passkey_id_to_requests = passkey_id.clone();
        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_update_request()
            .once()
            .returning(move |_, status, state| {
                let SignupCompleteState {
                    user_id,
                    passkey_id,
                    user_master_key_id,
                    ..
                } = serde_json::from_slice::<SignupCompleteState>(&state.unwrap()).unwrap();
                user_id_to_requests.lock().unwrap().4 = Some(user_id);
                user_master_key_id_to_requests.lock().unwrap().3 = Some(user_master_key_id);
                passkey_id_to_requests.lock().unwrap().3 = Some(passkey_id);
                assert_eq!(
                    status.unwrap(),
                    WebAuthnRequestKindAndStatus::Singup(SignupStatus::Completed)
                );

                Ok(())
            });

        // サインアップ完了処理
        auth_service
            .finish_signup(FinishSignupRequest {
                token: Vec::new(),
                reg: serde_json::from_str::<RegisterPublicKeyCredential>(
                    TEST_PUBLIC_KEY_CREDENTIAL,
                )
                .unwrap(),
                key_wrap: b"key_wrap".to_vec(),
                encrypted_passkey_name: b"encrypted passkey name".to_vec(),
            })
            .await
            .unwrap();

        // user_idの整合性チェック
        let user_id = user_id.lock().unwrap();
        assert_eq!(*user_id.0.as_ref().unwrap(), *user_id.1.as_ref().unwrap());
        assert_eq!(*user_id.0.as_ref().unwrap(), *user_id.2.as_ref().unwrap());
        assert_eq!(*user_id.0.as_ref().unwrap(), *user_id.3.as_ref().unwrap());
        assert_eq!(*user_id.0.as_ref().unwrap(), *user_id.4.as_ref().unwrap());

        // user_master_key_idの整合性チェック
        let user_master_key_id = user_master_key_id.lock().unwrap();
        assert_eq!(
            *user_master_key_id.0.as_ref().unwrap(),
            *user_master_key_id.1.as_ref().unwrap()
        );
        assert_eq!(
            *user_master_key_id.0.as_ref().unwrap(),
            *user_master_key_id.2.as_ref().unwrap(),
        );
        assert_eq!(
            *user_master_key_id.0.as_ref().unwrap(),
            *user_master_key_id.3.as_ref().unwrap(),
        );

        // passkey_idの整合性チェック
        let passkey_id = passkey_id.lock().unwrap();
        assert_eq!(
            *passkey_id.0.as_ref().unwrap(),
            *passkey_id.1.as_ref().unwrap()
        );
        assert_eq!(
            *passkey_id.0.as_ref().unwrap(),
            *passkey_id.2.as_ref().unwrap()
        );
        assert_eq!(
            *passkey_id.0.as_ref().unwrap(),
            *passkey_id.3.as_ref().unwrap()
        );
    });
}

#[test]
fn finish_signup_request_search_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = MockWebAuthnServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        // リポジトリ、サービス等の返り値設定
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|_| Err(UsecaseError::Db(DbError::QueryFailed)));

        // サインアップ完了処理
        let is_query_failed = auth_service
            .finish_signup(FinishSignupRequest {
                token: Vec::new(),
                reg: serde_json::from_str::<RegisterPublicKeyCredential>(
                    TEST_PUBLIC_KEY_CREDENTIAL,
                )
                .unwrap(),
                key_wrap: b"key_wrap".to_vec(),
                encrypted_passkey_name: b"encrypted passkey name".to_vec(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn finish_signup_kind_and_status_inconsistent() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = MockWebAuthnServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        // リポジトリ、サービス等の返り値設定
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(move |token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Singup(SignupStatus::Completed), // 不整合
                    state: TEST_SIGNUP_WAITING_AUTHENTICATION_STATE.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        // サインアップ完了処理
        let is_inconsistent_data_error = auth_service
            .finish_signup(FinishSignupRequest {
                token: Vec::new(),
                reg: serde_json::from_str::<RegisterPublicKeyCredential>(
                    TEST_PUBLIC_KEY_CREDENTIAL,
                )
                .unwrap(),
                key_wrap: b"key_wrap".to_vec(),
                encrypted_passkey_name: b"encrypted passkey name".to_vec(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::Application(ApplicationError::InconsistentData));
        assert!(is_inconsistent_data_error);
    })
}

#[test]
fn finish_signup_deserialize_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = MockWebAuthnServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        // リポジトリ、サービス等の返り値設定
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Singup(
                        SignupStatus::WaitingAuthentication,
                    ),
                    state: b"inconsistent state".to_vec(), // 不整合
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        // サインアップ完了処理
        let is_inconsistent_data_error = auth_service
            .finish_signup(FinishSignupRequest {
                token: Vec::new(),
                reg: serde_json::from_str::<RegisterPublicKeyCredential>(
                    TEST_PUBLIC_KEY_CREDENTIAL,
                )
                .unwrap(),
                key_wrap: b"key_wrap".to_vec(),
                encrypted_passkey_name: b"encrypted passkey name".to_vec(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::Application(ApplicationError::InconsistentData));
        assert!(is_inconsistent_data_error);
    });
}

#[test]
fn finish_signup_verification_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut webauthn = MockWebAuthnServiceInterface::new();
        webauthn
            .expect_finish_passkey_registration()
            .once()
            .returning(|_, _| Err(webauthn_rs::prelude::WebauthnError::InvalidExtensions));
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        // リポジトリ、サービス等の返り値設定
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Singup(
                        SignupStatus::WaitingAuthentication,
                    ),
                    state: TEST_SIGNUP_WAITING_AUTHENTICATION_STATE.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        // サインアップ完了処理
        let is_challenge_verification_failed = auth_service
            .finish_signup(FinishSignupRequest {
                token: Vec::new(),
                reg: serde_json::from_str::<RegisterPublicKeyCredential>(
                    TEST_PUBLIC_KEY_CREDENTIAL,
                )
                .unwrap(),
                key_wrap: b"key_wrap".to_vec(),
                encrypted_passkey_name: b"encrypted passkey name".to_vec(),
            })
            .await
            .is_err_and(|err| {
                err == UsecaseError::Verification(VerificationError::ChallengeVerificationFailed)
            });
        assert!(is_challenge_verification_failed);
    });
}

#[test]
fn finish_signup_passkey_registration_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut webauthn = MockWebAuthnServiceInterface::new();
        webauthn
            .expect_finish_passkey_registration()
            .once()
            .returning(|_, _| {
                Ok(serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY).unwrap())
            });
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        // リポジトリ、サービス等の返り値設定
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Singup(
                        SignupStatus::WaitingAuthentication,
                    ),
                    state: TEST_SIGNUP_WAITING_AUTHENTICATION_STATE.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        auth_service
            .transaction
            .repository
            .passkey
            .expect_create_passkey()
            .once()
            .returning(|_, _, _, _| Err(UsecaseError::Db(DbError::QueryFailed)));

        // サインアップ完了処理
        let is_query_failed = auth_service
            .finish_signup(FinishSignupRequest {
                token: Vec::new(),
                reg: serde_json::from_str::<RegisterPublicKeyCredential>(
                    TEST_PUBLIC_KEY_CREDENTIAL,
                )
                .unwrap(),
                key_wrap: b"key_wrap".to_vec(),
                encrypted_passkey_name: b"encrypted passkey name".to_vec(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn finish_signup_user_master_key_registration_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut webauthn = MockWebAuthnServiceInterface::new();
        webauthn
            .expect_finish_passkey_registration()
            .once()
            .returning(|_, _| {
                Ok(serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY).unwrap())
            });
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        // リポジトリ、サービス等の返り値設定
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Singup(
                        SignupStatus::WaitingAuthentication,
                    ),
                    state: TEST_SIGNUP_WAITING_AUTHENTICATION_STATE.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        auth_service
            .transaction
            .repository
            .passkey
            .expect_create_passkey()
            .once()
            .returning(
                move |user_id, encrypted_name, user_master_key_id, cred_data| {
                    let passkey_id = Uuid::now_v7();

                    Ok(Passkey {
                        id: passkey_id,
                        user_id: user_id,
                        encrypted_name,
                        name_encryption_user_master_key_id: user_master_key_id,
                        credential_id: cred_data.cred_id().to_vec(),
                        cred_data,
                        created_at: Utc::now(),
                        last_used_at: None,
                        revoked_at: None,
                    })
                },
            );

        auth_service
            .transaction
            .repository
            .trn_user_master_key
            .expect_create_user_master_key()
            .once()
            .returning(|_, _, _, _| Err(UsecaseError::Db(DbError::QueryFailed)));

        // サインアップ完了処理
        let is_qurey_failed = auth_service
            .finish_signup(FinishSignupRequest {
                token: Vec::new(),
                reg: serde_json::from_str::<RegisterPublicKeyCredential>(
                    TEST_PUBLIC_KEY_CREDENTIAL,
                )
                .unwrap(),
                key_wrap: b"key_wrap".to_vec(),
                encrypted_passkey_name: b"encrypted passkey name".to_vec(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_qurey_failed);
    });
}

#[test]
fn finish_signup_user_registration_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut webauthn = MockWebAuthnServiceInterface::new();
        webauthn
            .expect_finish_passkey_registration()
            .once()
            .returning(|_, _| {
                Ok(serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY).unwrap())
            });
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        // リポジトリ、サービス等の返り値設定
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Singup(
                        SignupStatus::WaitingAuthentication,
                    ),
                    state: TEST_SIGNUP_WAITING_AUTHENTICATION_STATE.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        auth_service
            .transaction
            .repository
            .passkey
            .expect_create_passkey()
            .once()
            .returning(
                move |user_id, encrypted_name, user_master_key_id, cred_data| {
                    let passkey_id = Uuid::now_v7();

                    Ok(Passkey {
                        id: passkey_id,
                        user_id: user_id,
                        encrypted_name,
                        name_encryption_user_master_key_id: user_master_key_id,
                        credential_id: cred_data.cred_id().to_vec(),
                        cred_data,
                        created_at: Utc::now(),
                        last_used_at: None,
                        revoked_at: None,
                    })
                },
            );

        auth_service
            .transaction
            .repository
            .trn_user_master_key
            .expect_create_user_master_key()
            .once()
            .returning(move |user_master_key_id, user_id, passkey_id, key_wrap| {
                Ok((
                    UserMasterKey {
                        id: user_master_key_id,
                        user_id: user_id,
                        created_at: Utc::now(),
                    },
                    UserMasterKeyWrap {
                        id: Uuid::new_v4(),
                        user_master_key_id,
                        source_passkey_id: passkey_id,
                        key_wrap,
                        created_at: Utc::now(),
                        revoked_at: None,
                    },
                ))
            });

        auth_service
            .transaction
            .repository
            .trn_user
            .expect_create_user()
            .once()
            .returning(|_, _, _, _, _| Err(UsecaseError::Db(DbError::QueryFailed)));

        // サインアップ完了処理
        let is_query_failed = auth_service
            .finish_signup(FinishSignupRequest {
                token: Vec::new(),
                reg: serde_json::from_str::<RegisterPublicKeyCredential>(
                    TEST_PUBLIC_KEY_CREDENTIAL,
                )
                .unwrap(),
                key_wrap: b"key_wrap".to_vec(),
                encrypted_passkey_name: b"encrypted passkey name".to_vec(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn finish_signup_user_session_issuance_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut webauthn = MockWebAuthnServiceInterface::new();
        webauthn
            .expect_finish_passkey_registration()
            .once()
            .returning(|_, _| {
                Ok(serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY).unwrap())
            });
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        // リポジトリ、サービス等の返り値設定
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(move |token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Singup(
                        SignupStatus::WaitingAuthentication,
                    ),
                    state: TEST_SIGNUP_WAITING_AUTHENTICATION_STATE.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        auth_service
            .transaction
            .repository
            .passkey
            .expect_create_passkey()
            .once()
            .returning(
                move |user_id, encrypted_name, user_master_key_id, cred_data| {
                    let passkey_id = Uuid::now_v7();

                    Ok(Passkey {
                        id: passkey_id,
                        user_id: user_id,
                        encrypted_name,
                        name_encryption_user_master_key_id: user_master_key_id,
                        credential_id: cred_data.cred_id().to_vec(),
                        cred_data,
                        created_at: Utc::now(),
                        last_used_at: None,
                        revoked_at: None,
                    })
                },
            );

        auth_service
            .transaction
            .repository
            .trn_user_master_key
            .expect_create_user_master_key()
            .once()
            .returning(move |user_master_key_id, user_id, passkey_id, key_wrap| {
                Ok((
                    UserMasterKey {
                        id: user_master_key_id,
                        user_id: user_id,
                        created_at: Utc::now(),
                    },
                    UserMasterKeyWrap {
                        id: Uuid::new_v4(),
                        user_master_key_id,
                        source_passkey_id: passkey_id,
                        key_wrap,
                        created_at: Utc::now(),
                        revoked_at: None,
                    },
                ))
            });

        auth_service
            .transaction
            .repository
            .trn_user
            .expect_create_user()
            .once()
            .returning(
                move |user_id, email, user_name, display_name, user_master_key_id| {
                    Ok(User {
                        id: user_id,
                        email,
                        name: user_name,
                        display_name,
                        current_user_master_key_id: user_master_key_id,
                        created_at: Utc::now(),
                        updated_at: Utc::now(),
                    })
                },
            );

        auth_service
            .transaction
            .repository
            .user_session
            .expect_issue_session()
            .once()
            .returning(|_, _| Err(UsecaseError::Db(DbError::QueryFailed)));

        // サインアップ完了処理
        let is_query_failed = auth_service
            .finish_signup(FinishSignupRequest {
                token: Vec::new(),
                reg: serde_json::from_str::<RegisterPublicKeyCredential>(
                    TEST_PUBLIC_KEY_CREDENTIAL,
                )
                .unwrap(),
                key_wrap: b"key_wrap".to_vec(),
                encrypted_passkey_name: b"encrypted passkey name".to_vec(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn finish_signup_request_update_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut webauthn = MockWebAuthnServiceInterface::new();
        webauthn
            .expect_finish_passkey_registration()
            .once()
            .returning(|_, _| {
                Ok(serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY).unwrap())
            });
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        // リポジトリ、サービス等の返り値設定
        auth_service
            .transaction
            .repository
            .user
            .expect_is_user_identifier_available()
            .returning(|_| Ok(true));

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(move |token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Singup(
                        SignupStatus::WaitingAuthentication,
                    ),
                    state: TEST_SIGNUP_WAITING_AUTHENTICATION_STATE.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        auth_service
            .transaction
            .repository
            .passkey
            .expect_create_passkey()
            .once()
            .returning(
                move |user_id, encrypted_name, user_master_key_id, cred_data| {
                    let passkey_id = Uuid::now_v7();

                    Ok(Passkey {
                        id: passkey_id,
                        user_id: user_id,
                        encrypted_name,
                        name_encryption_user_master_key_id: user_master_key_id,
                        credential_id: cred_data.cred_id().to_vec(),
                        cred_data,
                        created_at: Utc::now(),
                        last_used_at: None,
                        revoked_at: None,
                    })
                },
            );

        auth_service
            .transaction
            .repository
            .trn_user_master_key
            .expect_create_user_master_key()
            .once()
            .returning(move |user_master_key_id, user_id, passkey_id, key_wrap| {
                Ok((
                    UserMasterKey {
                        id: user_master_key_id,
                        user_id: user_id,
                        created_at: Utc::now(),
                    },
                    UserMasterKeyWrap {
                        id: Uuid::new_v4(),
                        user_master_key_id,
                        source_passkey_id: passkey_id,
                        key_wrap,
                        created_at: Utc::now(),
                        revoked_at: None,
                    },
                ))
            });

        auth_service
            .transaction
            .repository
            .trn_user
            .expect_create_user()
            .once()
            .returning(
                move |user_id, email, user_name, display_name, user_master_key_id| {
                    Ok(User {
                        id: user_id,
                        email,
                        name: user_name,
                        display_name,
                        current_user_master_key_id: user_master_key_id,
                        created_at: Utc::now(),
                        updated_at: Utc::now(),
                    })
                },
            );

        auth_service
            .transaction
            .repository
            .user_session
            .expect_issue_session()
            .once()
            .returning(move |_, valid_duration| {
                assert!(valid_duration > chrono::Duration::zero());

                Ok(generate_random_bytes(USER_SESSION_TOKEN_SIZE_IN_BYTE).unwrap())
            });

        auth_service
            .transaction
            .repository
            .webauthn_request
            .expect_update_request()
            .once()
            .returning(|_, _, _| Err(UsecaseError::Db(DbError::QueryFailed)));

        // サインアップ完了処理
        let is_query_failed = auth_service
            .finish_signup(FinishSignupRequest {
                token: Vec::new(),
                reg: serde_json::from_str::<RegisterPublicKeyCredential>(
                    TEST_PUBLIC_KEY_CREDENTIAL,
                )
                .unwrap(),
                key_wrap: b"key_wrap".to_vec(),
                encrypted_passkey_name: b"encrypted passkey name".to_vec(),
            })
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn normal_start_authentication() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut repository = MockRepository::new();
        repository.user.expect_get_user_auth_data().returning(|_| {
            Ok(UserAuthData {
                id: Uuid::now_v7(),
                email: "test@test.com".to_string(),
                name: "username".to_string(),
                display_name: "display name".to_string(),
                passkeys: [Passkey {
                    id: Uuid::now_v7(),
                    user_id: Uuid::now_v7(),
                    encrypted_name: b"encrypted_name".to_vec(),
                    name_encryption_user_master_key_id: Uuid::now_v7(),
                    credential_id: b"credential_id".to_vec(),
                    cred_data: serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY)
                        .unwrap(),
                    created_at: Utc::now(),
                    last_used_at: None,
                    revoked_at: None,
                }]
                .to_vec(),
            })
        });
        repository
            .webauthn_request
            .expect_create_request()
            .returning(|_, _, _, _| Ok(()));

        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut webauthn = MockWebAuthnServiceInterface::new();

        webauthn
            .expect_start_passkey_authentication()
            .once()
            .returning(|_| {
                Ok((
                    serde_json::from_str::<RequestChallengeResponse>(
                        TEST_REQUEST_CHALLENGE_RESPONSE,
                    )
                    .unwrap(),
                    serde_json::from_str::<PasskeyAuthentication>(TEST_PASSKEY_AUTHENTICATION)
                        .unwrap(),
                ))
            });

        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        let (request_token, response) = auth_service
            .start_authentication(UserIdentifierOption::Email("test@test.com".to_string()))
            .await
            .unwrap();

        assert_eq!(request_token.len(), WEBAUTHN_TOKEN_SIZE_IN_BYTE);
        assert_eq!(response.public_key.allow_credentials.len(), 1);
    });
}

#[test]
fn start_authentication_query_failed_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut repository = MockRepository::new();
        repository
            .user
            .expect_get_user_auth_data()
            .returning(|_| Err(UsecaseError::Db(DbError::QueryFailed)));
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = MockWebAuthnServiceInterface::new();

        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        let is_passkey_not_found_error = auth_service
            .start_authentication(UserIdentifierOption::Email("test@test.com".to_string()))
            .await
            .is_err_and(|err| {
                err == UsecaseError::Verification(VerificationError::PasskeyNotFound)
            });
        assert!(is_passkey_not_found_error);
    });
}

#[test]
fn start_authentication_passkey_not_found_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut repository = MockRepository::new();
        repository.user.expect_get_user_auth_data().returning(|_| {
            Ok(UserAuthData {
                id: Uuid::now_v7(),
                email: "test@test.com".to_string(),
                name: "username".to_string(),
                display_name: "display name".to_string(),
                passkeys: [].to_vec(),
            })
        });
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let webauthn = MockWebAuthnServiceInterface::new();

        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        let is_passkey_not_found = auth_service
            .start_authentication(UserIdentifierOption::Email("test@test.com".to_string()))
            .await
            .is_err_and(|err| {
                err == UsecaseError::Verification(VerificationError::PasskeyNotFound)
            });
        assert!(is_passkey_not_found);
    });
}

#[test]
fn start_authentication_challenge_request_failed() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut repository = MockRepository::new();
        repository.user.expect_get_user_auth_data().returning(|_| {
            Ok(UserAuthData {
                id: Uuid::now_v7(),
                email: "test@test.com".to_string(),
                name: "username".to_string(),
                display_name: "display name".to_string(),
                passkeys: [Passkey {
                    id: Uuid::now_v7(),
                    user_id: Uuid::now_v7(),
                    encrypted_name: b"encrypted_name".to_vec(),
                    name_encryption_user_master_key_id: Uuid::now_v7(),
                    credential_id: b"credential_id".to_vec(),
                    cred_data: serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY)
                        .unwrap(),
                    created_at: Utc::now(),
                    last_used_at: None,
                    revoked_at: None,
                }]
                .to_vec(),
            })
        });

        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut webauthn = MockWebAuthnServiceInterface::new();

        webauthn
            .expect_start_passkey_authentication()
            .once()
            .returning(|_| Err(WebauthnError::ChallengePersistenceError));

        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        let is_internal_server_error = auth_service
            .start_authentication(UserIdentifierOption::Email("test@test.com".to_string()))
            .await
            .is_err_and(|err| err == UsecaseError::InternalServerError);
        assert!(is_internal_server_error);
    });
}

#[test]
fn start_authentication_request_creation_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut repository = MockRepository::new();
        repository.user.expect_get_user_auth_data().returning(|_| {
            Ok(UserAuthData {
                id: Uuid::now_v7(),
                email: "test@test.com".to_string(),
                name: "username".to_string(),
                display_name: "display name".to_string(),
                passkeys: [Passkey {
                    id: Uuid::now_v7(),
                    user_id: Uuid::now_v7(),
                    encrypted_name: b"encrypted_name".to_vec(),
                    name_encryption_user_master_key_id: Uuid::now_v7(),
                    credential_id: b"credential_id".to_vec(),
                    cred_data: serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY)
                        .unwrap(),
                    created_at: Utc::now(),
                    last_used_at: None,
                    revoked_at: None,
                }]
                .to_vec(),
            })
        });
        repository
            .webauthn_request
            .expect_create_request()
            .returning(|_, _, _, _| Err(UsecaseError::Db(DbError::QueryFailed)));

        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut webauthn = MockWebAuthnServiceInterface::new();

        webauthn
            .expect_start_passkey_authentication()
            .once()
            .returning(|_| {
                Ok((
                    serde_json::from_str::<RequestChallengeResponse>(
                        TEST_REQUEST_CHALLENGE_RESPONSE,
                    )
                    .unwrap(),
                    serde_json::from_str::<PasskeyAuthentication>(TEST_PASSKEY_AUTHENTICATION)
                        .unwrap(),
                ))
            });

        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        let is_query_failed = auth_service
            .start_authentication(UserIdentifierOption::Email("test@test.com".to_string()))
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn normal_finish_authentication() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut repository = MockRepository::new();
        repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Authentication(
                        AuthenticationStatus::Waiting,
                    ),
                    state: TEST_PASSKEY_AUTHENTICATION.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        repository
            .passkey
            .expect_get_active_by_credential_id()
            .once()
            .returning(|_| {
                Ok(Passkey {
                    id: Uuid::now_v7(),
                    user_id: Uuid::now_v7(),
                    encrypted_name: b"encrypted_name".to_vec(),
                    name_encryption_user_master_key_id: Uuid::now_v7(),
                    credential_id: b"cred_id".to_vec(),
                    cred_data: serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY)
                        .unwrap(),
                    created_at: Utc::now(),
                    last_used_at: None,
                    revoked_at: None,
                })
            });

        repository
            .passkey
            .expect_update_credential()
            .once()
            .returning(|_| Ok(()));

        repository
            .user_session
            .expect_issue_session()
            .once()
            .returning(|_, _| Ok(generate_random_bytes(USER_SESSION_TOKEN_SIZE_IN_BYTE).unwrap()));

        repository
            .webauthn_request
            .expect_update_request()
            .once()
            .returning(|_, status, _| {
                assert_eq!(
                    status.unwrap(),
                    WebAuthnRequestKindAndStatus::Authentication(AuthenticationStatus::Completed)
                );
                Ok(())
            });

        let mut webauthn = MockWebAuthnServiceInterface::new();
        let passkey = serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY).unwrap();
        let test_authentication_result =
            serde_json::from_value::<AuthenticationResult>(serde_json::json!({
                "cred_id": passkey.cred_id(),
                "needs_update": true,
                "user_verified": true,
                "backup_state": false,
                "backup_eligible": false,
                "counter": 1,
                "extensions": {}
            }))
            .unwrap();
        webauthn
            .expect_finish_passkey_authentication()
            .once()
            .returning(move |_, _| Ok(test_authentication_result.clone()));

        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mail = MockMailServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        let public_key_credential =
            serde_json::from_value::<PublicKeyCredential>(serde_json::json!({
                "id": "AQID",
                "rawId": "AQID",
                "type": "public-key",
                "response": {
                    "authenticatorData": "AQID",
                    "clientDataJSON": "AQID",
                    "signature": "AQID",
                    "userHandle": null
                }
            }))
            .unwrap();
        let session_token = auth_service
            .finish_authentication(FinishAuthenticationRequest {
                token: Vec::new(),
                reg: public_key_credential,
            })
            .await
            .unwrap();

        assert_eq!(session_token.len(), USER_SESSION_TOKEN_SIZE_IN_BYTE);
    });
}

#[test]
fn finish_authentication_request_query_failed() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut repository = MockRepository::new();
        repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|_| Err(UsecaseError::Db(DbError::QueryFailed)));

        let webauthn = MockWebAuthnServiceInterface::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mail = MockMailServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        let public_key_credential =
            serde_json::from_value::<PublicKeyCredential>(serde_json::json!({
                "id": "AQID",
                "rawId": "AQID",
                "type": "public-key",
                "response": {
                    "authenticatorData": "AQID",
                    "clientDataJSON": "AQID",
                    "signature": "AQID",
                    "userHandle": null
                }
            }))
            .unwrap();
        let is_query_failed = auth_service
            .finish_authentication(FinishAuthenticationRequest {
                token: Vec::new(),
                reg: public_key_credential,
            })
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn finish_authentication_inconsistent_status() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut repository = MockRepository::new();
        repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Authentication(
                        AuthenticationStatus::Completed, // 完了になっている
                    ),
                    state: TEST_PASSKEY_AUTHENTICATION.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        let webauthn = MockWebAuthnServiceInterface::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mail = MockMailServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        let public_key_credential =
            serde_json::from_value::<PublicKeyCredential>(serde_json::json!({
                "id": "AQID",
                "rawId": "AQID",
                "type": "public-key",
                "response": {
                    "authenticatorData": "AQID",
                    "clientDataJSON": "AQID",
                    "signature": "AQID",
                    "userHandle": null
                }
            }))
            .unwrap();
        let is_inconsistent_data_error = auth_service
            .finish_authentication(FinishAuthenticationRequest {
                token: Vec::new(),
                reg: public_key_credential,
            })
            .await
            .is_err_and(|err| err == UsecaseError::Application(ApplicationError::InconsistentData));
        assert!(is_inconsistent_data_error);
    });
}

#[test]
fn finish_authentication_inconsistent_state() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut repository = MockRepository::new();
        repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Authentication(
                        AuthenticationStatus::Waiting,
                    ),
                    state: [255, 255, 255].to_vec(), // 無効なstate
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        let webauthn = MockWebAuthnServiceInterface::new();
        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mail = MockMailServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        let public_key_credential =
            serde_json::from_value::<PublicKeyCredential>(serde_json::json!({
                "id": "AQID",
                "rawId": "AQID",
                "type": "public-key",
                "response": {
                    "authenticatorData": "AQID",
                    "clientDataJSON": "AQID",
                    "signature": "AQID",
                    "userHandle": null
                }
            }))
            .unwrap();
        let is_inconsistent_data = auth_service
            .finish_authentication(FinishAuthenticationRequest {
                token: Vec::new(),
                reg: public_key_credential,
            })
            .await
            .is_err_and(|err| err == UsecaseError::Application(ApplicationError::InconsistentData));
        assert!(is_inconsistent_data);
    });
}

#[test]
fn finish_authentication_verification_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut repository = MockRepository::new();
        repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Authentication(
                        AuthenticationStatus::Waiting,
                    ),
                    state: TEST_PASSKEY_AUTHENTICATION.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        let mut webauthn = MockWebAuthnServiceInterface::new();
        webauthn
            .expect_finish_passkey_authentication()
            .once()
            .returning(move |_, _| Err(WebauthnError::InvalidExtensions));

        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mail = MockMailServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        let public_key_credential =
            serde_json::from_value::<PublicKeyCredential>(serde_json::json!({
                "id": "AQID",
                "rawId": "AQID",
                "type": "public-key",
                "response": {
                    "authenticatorData": "AQID",
                    "clientDataJSON": "AQID",
                    "signature": "AQID",
                    "userHandle": null
                }
            }))
            .unwrap();

        let is_challenge_verification_error = auth_service
            .finish_authentication(FinishAuthenticationRequest {
                token: Vec::new(),
                reg: public_key_credential,
            })
            .await
            .is_err_and(|err| {
                err == UsecaseError::Verification(VerificationError::ChallengeVerificationFailed)
            });
        assert!(is_challenge_verification_error);
    });
}

#[test]
fn finish_authentication_get_passkey_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut repository = MockRepository::new();
        repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Authentication(
                        AuthenticationStatus::Waiting,
                    ),
                    state: TEST_PASSKEY_AUTHENTICATION.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        repository
            .passkey
            .expect_get_active_by_credential_id()
            .once()
            .returning(|_| Err(UsecaseError::Db(DbError::QueryFailed)));

        let mut webauthn = MockWebAuthnServiceInterface::new();
        let passkey = serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY).unwrap();
        let test_authentication_result =
            serde_json::from_value::<AuthenticationResult>(serde_json::json!({
                "cred_id": passkey.cred_id(),
                "needs_update": true,
                "user_verified": true,
                "backup_state": false,
                "backup_eligible": false,
                "counter": 1,
                "extensions": {}
            }))
            .unwrap();
        webauthn
            .expect_finish_passkey_authentication()
            .once()
            .returning(move |_, _| Ok(test_authentication_result.clone()));

        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mail = MockMailServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        let public_key_credential =
            serde_json::from_value::<PublicKeyCredential>(serde_json::json!({
                "id": "AQID",
                "rawId": "AQID",
                "type": "public-key",
                "response": {
                    "authenticatorData": "AQID",
                    "clientDataJSON": "AQID",
                    "signature": "AQID",
                    "userHandle": null
                }
            }))
            .unwrap();
        let is_query_failed = auth_service
            .finish_authentication(FinishAuthenticationRequest {
                token: Vec::new(),
                reg: public_key_credential,
            })
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn finish_authentication_user_unverified() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut repository = MockRepository::new();
        repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Authentication(
                        AuthenticationStatus::Waiting,
                    ),
                    state: TEST_PASSKEY_AUTHENTICATION.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        let mut webauthn = MockWebAuthnServiceInterface::new();
        let passkey = serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY).unwrap();
        let test_authentication_result =
            serde_json::from_value::<AuthenticationResult>(serde_json::json!({
                "cred_id": passkey.cred_id(),
                "needs_update": true,
                "user_verified": false, // ユーザ認証無し
                "backup_state": false,
                "backup_eligible": false,
                "counter": 1,
                "extensions": {}
            }))
            .unwrap();
        webauthn
            .expect_finish_passkey_authentication()
            .once()
            .returning(move |_, _| Ok(test_authentication_result.clone()));

        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mail = MockMailServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        let public_key_credential =
            serde_json::from_value::<PublicKeyCredential>(serde_json::json!({
                "id": "AQID",
                "rawId": "AQID",
                "type": "public-key",
                "response": {
                    "authenticatorData": "AQID",
                    "clientDataJSON": "AQID",
                    "signature": "AQID",
                    "userHandle": null
                }
            }))
            .unwrap();
        let is_verification_error = auth_service
            .finish_authentication(FinishAuthenticationRequest {
                token: Vec::new(),
                reg: public_key_credential,
            })
            .await
            .is_err_and(|err| {
                err == UsecaseError::Verification(VerificationError::ChallengeVerificationFailed)
            });
        assert!(is_verification_error);
    });
}

#[test]
fn finish_authentication_passkey_update_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut repository = MockRepository::new();
        repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Authentication(
                        AuthenticationStatus::Waiting,
                    ),
                    state: TEST_PASSKEY_AUTHENTICATION.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        repository
            .passkey
            .expect_get_active_by_credential_id()
            .once()
            .returning(|_| {
                Ok(Passkey {
                    id: Uuid::now_v7(),
                    user_id: Uuid::now_v7(),
                    encrypted_name: b"encrypted_name".to_vec(),
                    name_encryption_user_master_key_id: Uuid::now_v7(),
                    credential_id: b"cred_id".to_vec(),
                    cred_data: serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY)
                        .unwrap(),
                    created_at: Utc::now(),
                    last_used_at: None,
                    revoked_at: None,
                })
            });

        repository
            .passkey
            .expect_update_credential()
            .once()
            .returning(|_| Err(UsecaseError::Db(DbError::QueryFailed)));

        let mut webauthn = MockWebAuthnServiceInterface::new();
        let passkey = serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY).unwrap();
        let test_authentication_result =
            serde_json::from_value::<AuthenticationResult>(serde_json::json!({
                "cred_id": passkey.cred_id(),
                "needs_update": true,
                "user_verified": true,
                "backup_state": false,
                "backup_eligible": false,
                "counter": 1,
                "extensions": {}
            }))
            .unwrap();
        webauthn
            .expect_finish_passkey_authentication()
            .once()
            .returning(move |_, _| Ok(test_authentication_result.clone()));

        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mail = MockMailServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        let public_key_credential =
            serde_json::from_value::<PublicKeyCredential>(serde_json::json!({
                "id": "AQID",
                "rawId": "AQID",
                "type": "public-key",
                "response": {
                    "authenticatorData": "AQID",
                    "clientDataJSON": "AQID",
                    "signature": "AQID",
                    "userHandle": null
                }
            }))
            .unwrap();
        let is_query_failed = auth_service
            .finish_authentication(FinishAuthenticationRequest {
                token: Vec::new(),
                reg: public_key_credential,
            })
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn finish_authentication_session_issuance_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut repository = MockRepository::new();
        repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Authentication(
                        AuthenticationStatus::Waiting,
                    ),
                    state: TEST_PASSKEY_AUTHENTICATION.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        repository
            .passkey
            .expect_get_active_by_credential_id()
            .once()
            .returning(|_| {
                Ok(Passkey {
                    id: Uuid::now_v7(),
                    user_id: Uuid::now_v7(),
                    encrypted_name: b"encrypted_name".to_vec(),
                    name_encryption_user_master_key_id: Uuid::now_v7(),
                    credential_id: b"cred_id".to_vec(),
                    cred_data: serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY)
                        .unwrap(),
                    created_at: Utc::now(),
                    last_used_at: None,
                    revoked_at: None,
                })
            });

        repository
            .passkey
            .expect_update_credential()
            .once()
            .returning(|_| Ok(()));

        repository
            .user_session
            .expect_issue_session()
            .once()
            .returning(|_, _| Err(UsecaseError::Db(DbError::QueryFailed)));

        let mut webauthn = MockWebAuthnServiceInterface::new();
        let passkey = serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY).unwrap();
        let test_authentication_result =
            serde_json::from_value::<AuthenticationResult>(serde_json::json!({
                "cred_id": passkey.cred_id(),
                "needs_update": true,
                "user_verified": true,
                "backup_state": false,
                "backup_eligible": false,
                "counter": 1,
                "extensions": {}
            }))
            .unwrap();
        webauthn
            .expect_finish_passkey_authentication()
            .once()
            .returning(move |_, _| Ok(test_authentication_result.clone()));

        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mail = MockMailServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        let public_key_credential =
            serde_json::from_value::<PublicKeyCredential>(serde_json::json!({
                "id": "AQID",
                "rawId": "AQID",
                "type": "public-key",
                "response": {
                    "authenticatorData": "AQID",
                    "clientDataJSON": "AQID",
                    "signature": "AQID",
                    "userHandle": null
                }
            }))
            .unwrap();
        let is_query_failed = auth_service
            .finish_authentication(FinishAuthenticationRequest {
                token: Vec::new(),
                reg: public_key_credential,
            })
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}

#[test]
fn finish_authentication_update_request_error() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut repository = MockRepository::new();
        repository
            .webauthn_request
            .expect_get_valid_request_by_token()
            .once()
            .returning(|token| {
                Ok(WebAuthnRequest {
                    id: Uuid::now_v7(),
                    token,
                    kind_and_status: WebAuthnRequestKindAndStatus::Authentication(
                        AuthenticationStatus::Waiting,
                    ),
                    state: TEST_PASSKEY_AUTHENTICATION.as_bytes().to_vec(),
                    expires_at: Utc::now(),
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        repository
            .passkey
            .expect_get_active_by_credential_id()
            .once()
            .returning(|_| {
                Ok(Passkey {
                    id: Uuid::now_v7(),
                    user_id: Uuid::now_v7(),
                    encrypted_name: b"encrypted_name".to_vec(),
                    name_encryption_user_master_key_id: Uuid::now_v7(),
                    credential_id: b"cred_id".to_vec(),
                    cred_data: serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY)
                        .unwrap(),
                    created_at: Utc::now(),
                    last_used_at: None,
                    revoked_at: None,
                })
            });

        repository
            .passkey
            .expect_update_credential()
            .once()
            .returning(|_| Ok(()));

        repository
            .user_session
            .expect_issue_session()
            .once()
            .returning(|_, _| Ok(generate_random_bytes(USER_SESSION_TOKEN_SIZE_IN_BYTE).unwrap()));

        repository
            .webauthn_request
            .expect_update_request()
            .once()
            .returning(|_, _, _| Err(UsecaseError::Db(DbError::QueryFailed)));

        let mut webauthn = MockWebAuthnServiceInterface::new();
        let passkey = serde_json::from_str::<webauthn_rs::prelude::Passkey>(TEST_PASSKEY).unwrap();
        let test_authentication_result =
            serde_json::from_value::<AuthenticationResult>(serde_json::json!({
                "cred_id": passkey.cred_id(),
                "needs_update": true,
                "user_verified": true,
                "backup_state": false,
                "backup_eligible": false,
                "counter": 1,
                "extensions": {}
            }))
            .unwrap();
        webauthn
            .expect_finish_passkey_authentication()
            .once()
            .returning(move |_, _| Ok(test_authentication_result.clone()));

        let transaction = TestTransactionRunner::new(repository);
        let repository = MockRepository::new();
        let mail = MockMailServiceInterface::new();
        let mut auth_service =
            AuthenticationService::new(repository, mail, transaction, Arc::new(webauthn));

        let public_key_credential =
            serde_json::from_value::<PublicKeyCredential>(serde_json::json!({
                "id": "AQID",
                "rawId": "AQID",
                "type": "public-key",
                "response": {
                    "authenticatorData": "AQID",
                    "clientDataJSON": "AQID",
                    "signature": "AQID",
                    "userHandle": null
                }
            }))
            .unwrap();
        let is_query_failed = auth_service
            .finish_authentication(FinishAuthenticationRequest {
                token: Vec::new(),
                reg: public_key_credential,
            })
            .await
            .is_err_and(|err| err == UsecaseError::Db(DbError::QueryFailed));
        assert!(is_query_failed);
    });
}
