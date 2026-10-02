use std::sync::{Arc, Mutex};

use chrono::Utc;
use uuid::Uuid;

use crate::usecase::{
    error::{ApplicationError, DbError, UsecaseError, ValidationError},
    port::{
        persistence::{
            authentication::webauthn_request_repository::WEBAUTHN_TOKEN_SIZE_IN_BYTE,
            dto::webauthn_request::WebAuthnRequest,
        },
        service::{
            authentication_service::AuthenticationServiceInterface,
            mail_service::MockMailServiceInterface,
        },
    },
    segments::webauthn_request::{RegistrationStatus, SignupStatus, WebAuthnRequestKindAndStatus},
    service::{
        authentication_service::{
            AuthenticationService, mock_repository::MockRepository,
            test_transaction_runner::TestTransactionRunner,
        },
        dto::webauthn_request::{SignupWaitingAuthenticationState, VerifyEmailRequest},
    },
};

#[test]
fn normal_start_signup() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut auth_service = AuthenticationService::new(repository, mail, transaction).unwrap();

        // 引数のバリデーション etc.
        let token = Arc::new(Mutex::new((None::<Vec<u8>>, None::<Vec<u8>>)));
        let email = Arc::new(Mutex::new((None::<String>, None::<String>)));
        let repository_token = token.clone();
        let repository_email = email.clone();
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
fn abnormal_start_signup() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut auth_service = AuthenticationService::new(repository, mail, transaction).unwrap();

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

        // メール側のエラーケース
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
fn normal_get_signup_email() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut auth_service = AuthenticationService::new(repository, mail, transaction).unwrap();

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
fn abnormal_get_signup_email() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut auth_service = AuthenticationService::new(repository, mail, transaction).unwrap();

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
        let mut auth_service = AuthenticationService::new(repository, mail, transaction).unwrap();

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
                assert_eq!(state.display_name, "display_name");

                Ok(())
            });

        let res = auth_service
            .verify_email(VerifyEmailRequest {
                token: Vec::new(),
                email: "test@test.com".to_string(),
                user_name: "user_name".to_string(),
                display_name: "display name".to_string(),
            })
            .await
            .unwrap();
        assert_eq!(res.public_key.user.name, "user_name".to_string());
        assert_eq!(res.public_key.user.display_name, "display name".to_string());
    });
}

#[test]
fn abnormal_verify_email() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let repository = MockRepository::new();
        let transaction = TestTransactionRunner::new(repository);
        let mail = MockMailServiceInterface::new();
        let repository = MockRepository::new();
        let mut auth_service = AuthenticationService::new(repository, mail, transaction).unwrap();

        // リクエスト検索エラー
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

        // リクエストのステータス不整合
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

        // メールアドレス抽出エラー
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

        // メールアドレス不整合エラー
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
