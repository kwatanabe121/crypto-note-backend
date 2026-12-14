use std::{env, sync::Arc};

use aws_config::BehaviorVersion;
use axum::Router;
#[cfg(debug_assertions)]
use crypto_note::infrastructure::mail::stdout::stdout_mail_service::StdoutMailService;
use crypto_note::{
    infrastructure::{
        mail::{MailBackend, resend::resend_mail_service::ResendMailService},
        persistence::{
            s3_client_service::S3ClientService,
            s3_constants::content_payload_bucket,
            toasty::{
                toasty_repository::ToastyRepository,
                toasty_transaction_runner::ToastyTransactionRunner,
            },
        },
    },
    presentation::{
        authentication::auth_handler::create_auth_handler, handler::create_handler,
        key::key_handler::create_key_handler,
        middleware::authentication_middleware::AuthMiddlewareState,
        session::session_handler::create_session_handler,
        user_setting::user_setting_handler::create_user_setting_handler,
        vault::vault_handler::create_vault_handler,
    },
    usecase::service::{
        authentication_service::AuthenticationService, key_service::KeyService,
        vault_service::VaultService,
    },
};
#[cfg(debug_assertions)]
use dotenvy::dotenv;
use resend_rs::Resend;
use tracing::info;
use webauthn_rs::prelude::Url;

#[tokio::main]
async fn main() {
    // load .env if exists
    #[cfg(debug_assertions)]
    dotenv().ok();

    content_payload_bucket();

    // log setting
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_ansi(false)
        .init();

    // s3 client
    let builder = aws_config::defaults(BehaviorVersion::latest());

    #[cfg(debug_assertions)]
    let builder = builder
        .endpoint_url("http://localstack:4566")
        .profile_name("localstack");

    let config = builder.load().await;
    let s3_builder = aws_sdk_s3::config::Builder::from(&config);

    #[cfg(debug_assertions)]
    let s3_builder = s3_builder.force_path_style(true);

    let s3_config = s3_builder.build();
    let client = aws_sdk_s3::Client::from_conf(s3_config);
    let s3_client = S3ClientService::new(client);

    // DB connection
    let url = env::var("DATABASE_URL").expect("DATABASE_URL is missing in env");
    let db = toasty::Db::builder()
        .models(crypto_note::models())
        .connect(&url)
        .await
        .expect("failed to establish connection to db");

    // repositories
    let repository = ToastyRepository::new(db.clone(), s3_client.clone());

    // transaction runner
    let transaction_runner = ToastyTransactionRunner::new(db.clone(), s3_client.clone());

    // mail
    let base_url = env::var("URL").expect("URL not set");
    let mail_backend = match env::var("MAIL_BACKEND") {
        Ok(value) => value,
        Err(env::VarError::NotPresent) => String::from("resend"),
        Err(err) => panic!("failed to read MAIL_BACKEND: {err}"),
    };
    let mail_service = match mail_backend.as_str() {
        #[cfg(debug_assertions)]
        "stdout" => MailBackend::Stdout(StdoutMailService::new(base_url)),

        "resend" => {
            let mail_address = env::var("MAIL_ADDRESS").expect("MAIL_ADDRESS not set");
            let resend_api_key = env::var("RESEND_API_KEY").expect("RESEND_API_KEY not set");
            let resend = Resend::new(&resend_api_key);
            let mail_service = ResendMailService::new(base_url, mail_address, resend)
                .expect("failed to initialize resend mail service");

            // メール送信チェック
            #[cfg(not(debug_assertions))]
            {
                let test_mail_to = env::var("TEST_MAIL_TO").expect("TEST_MAIL_TO not set");
                mail_service
                    .send_test_mail(test_mail_to)
                    .await
                    .expect("failed to send test mail. check Resend's api key");
            }

            MailBackend::Resend(mail_service)
        }

        value => panic!("invalid MAIL_BACKEND: {value:?}; expected stdout or resend"),
    };

    // webauthn
    let rp_id = env::var("RP_ID").expect("RP_ID not set");
    let url_env = env::var("URL").expect("URL not set");
    let url = Url::parse(&url_env).expect("failed to parse URL");
    let webauthn = webauthn_rs::WebauthnBuilder::new(&rp_id, &url)
        .expect("failed to build webauthn_rs::WebauthnBuilder")
        .build()
        .expect("failed to build webauthn_rs::Webauthn");
    let webauthn = Arc::new(webauthn);

    // services
    let auth_service = AuthenticationService::new(
        repository.clone(),
        mail_service.clone(),
        transaction_runner.clone(),
        webauthn.clone(),
    );
    let key_service = KeyService::new(repository.clone());
    let vault_service = VaultService::new(repository.clone(), transaction_runner.clone());

    // middlware state
    let auth_middleware_state = AuthMiddlewareState {
        auth_service: auth_service.clone(),
    };

    // run server
    let auth_handler = create_auth_handler(auth_service.clone());
    let key_handler = create_key_handler(key_service);
    let vault_handler = create_vault_handler(vault_service);
    let session_handler = create_session_handler(auth_service.clone());
    let user_setting_handler = create_user_setting_handler(auth_service.clone());
    let app = Router::new().nest(
        "/api",
        create_handler(
            auth_handler,
            key_handler,
            vault_handler,
            session_handler,
            user_setting_handler,
            auth_middleware_state,
            url_env,
        ),
    );

    let addr = "0.0.0.0:8080";
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind port 8080");
    info!("server is listening on {addr}");

    axum::serve(listener, app).await.expect("server failed");
}
