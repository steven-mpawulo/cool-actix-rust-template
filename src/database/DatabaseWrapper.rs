use std::env;
use std::time::Duration;
use sea_orm::{ConnectOptions, Database, DatabaseConnection};

pub struct DatabaseWrapper;

impl DatabaseWrapper {
    pub async fn connect_db() -> DatabaseConnection {
        let url = format!(
            "postgres://{}:{}@{}:{}/{}",
            env::var("DB_USER").unwrap(),
            env::var("DB_PASSWORD").unwrap(),
            env::var("DB_HOST").unwrap(),
            env::var("DB_PORT").unwrap_or("5432".into()),
            env::var("DB_NAME").unwrap(),
        );

        let mut opt = ConnectOptions::new(url);

        opt.max_connections(10)
            .min_connections(1)
            .connect_timeout(Duration::from_secs(8))
            .acquire_timeout(Duration::from_secs(8))
            .idle_timeout(Duration::from_secs(300))
            .max_lifetime(Duration::from_secs(1800))
            .sqlx_logging(true);

        Database::connect(opt).await.unwrap()
    }
}
