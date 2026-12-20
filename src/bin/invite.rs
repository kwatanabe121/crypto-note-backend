use std::{env, sync::Arc};

use aws_config::BehaviorVersion;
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
    usecase::{
        port::service::authentication_service::AuthenticationServiceInterface,
        service::authentication_service::AuthenticationService,
    },
};
#[cfg(debug_assertions)]
use dotenvy::dotenv;
use lambda_runtime::{Error, LambdaEvent, service_fn};
use resend_rs::Resend;
use webauthn_rs::prelude::Url;

async fn handler(event: LambdaEvent<serde_json::Value>) -> Result<(), Error> {
    // email
    let email = event.payload["email"]
        .as_str()
        .expect("\"email\" not provided");

    send_invite(email).await
}

async fn send_invite(email: &str) -> Result<(), Error> {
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

    // secrets manager
    let secrets = aws_sdk_secretsmanager::Client::new(&config);

    // DB connection
    let arn = env::var("SECRET_ARN_DATABASE_URL").expect("SECRET_ARN_DATABASE_URL not set");
    let url_secret = secrets
        .get_secret_value()
        .secret_id(arn)
        .send()
        .await
        .expect("failed to get database url secret");
    let url = url_secret.secret_string().unwrap().to_string();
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
            let api_key_arn =
                env::var("SECRET_ARN_RESEND_API_KEY").expect("SECRET_ARN_RESEND_API_KEY not set");
            let api_key_secret = secrets
                .get_secret_value()
                .secret_id(api_key_arn)
                .send()
                .await
                .expect("failed to get resend api key secret");
            let resend_api_key = api_key_secret.secret_string().unwrap().to_string();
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
    let url = env::var("URL").expect("URL not set");
    let url = Url::parse(&url).expect("failed to parse URL");
    let webauthn = webauthn_rs::WebauthnBuilder::new(&rp_id, &url)
        .expect("failed to build webauthn_rs::WebauthnBuilder")
        .build()
        .expect("failed to build webauthn_rs::Webauthn");
    let webauthn = Arc::new(webauthn);

    // services
    let mut auth_service = AuthenticationService::new(
        repository.clone(),
        mail_service.clone(),
        transaction_runner.clone(),
        webauthn.clone(),
    );

    // invitation
    auth_service
        .start_signup(email.to_string())
        .await
        .expect("failed to start signup");

    println!("invitation sent");

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    #[cfg(debug_assertions)]
    dotenv().ok();

    content_payload_bucket();

    let mut args = env::args().skip(1);

    match args.next().as_deref() {
        Some("--once") => {
            let email = args.next().ok_or("email argument is required")?;
            if args.next().is_some() {
                return Err("too many arguments".into());
            }

            let email = email.trim();
            if email.is_empty() {
                return Err("email must not be empty".into());
            }
            send_invite(email).await
        }
        None => lambda_runtime::run(service_fn(handler)).await,
        Some(_) => Err("usage: inivite --once <email>".into()),
    }
}
