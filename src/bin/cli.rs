use std::env;

#[cfg(debug_assertions)]
use dotenvy::dotenv;
use toasty_cli::{Config, ToastyCli};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // load .env if exists
    #[cfg(debug_assertions)]
    dotenv().ok();

    let config = Config::load()?;

    let url = env::var("DATABASE_URL").expect("DATABASE_URL is missing in env");
    let db = toasty::Db::builder()
        .models(crypto_note::migration_models())
        .connect(&url)
        .await?;

    let cli = ToastyCli::with_config(db, config);
    cli.parse_and_run().await?;

    Ok(())
}
