use actix_web::{web, App, HttpServer};
#[path = "return-object/ReturnObject.rs"]
pub mod return_object;
#[path = "services/ServiceRegistry.rs"]
pub mod action_registry;
use action_registry::ServiceRegistry;
#[path = "services/TestService.rs"]
pub mod test_service;
#[path = "controller/Controller.rs"]
pub mod controller;
use controller::{ping_me, start};
use dotenvy::dotenv;
use log::info;

#[path = "database/DatabaseWrapper.rs"]
pub mod database;
use database::DatabaseWrapper;

#[path = "database/models/SampleModel.rs"]
pub mod sample_model;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init_from_env(env_logger::Env::default().default_filter_or("info"));

    // we shall connect to our database here
    info!("Connecting to database...");
    let db_connection = DatabaseWrapper::connect_db().await;
    let shared_db = web::Data::new(db_connection);
    info!("Connected to database!");

    // we shall register our services here
    let mut registry = ServiceRegistry::new();
    registry.register("Test", test_service::TestService);
    let shared_registry = web::Data::new(registry);

    HttpServer::new(move || {
        App::new()
            .app_data(shared_registry.clone())
            .app_data(shared_db.clone())
            .service(ping_me)
            .service(start)
    })
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
