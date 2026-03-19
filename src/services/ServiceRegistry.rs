use std::pin::Pin;
use std::future::Future;
use std::collections::HashMap;
use serde_json::Value;
use sea_orm::DatabaseConnection;
use crate::return_object::ReturnObject;

// this works as our interface (Trait)
pub trait Service: Send + Sync {
    fn process<'a>(&'a self, action: &'a str, data: &'a Value, db_conn: &'a DatabaseConnection) -> Pin<Box<dyn Future<Output = ReturnObject> + Send + 'a>>;
}

// the service manager
pub struct ServiceRegistry {
    services: HashMap<String, Box<dyn Service>>,
}

impl ServiceRegistry {
    pub fn new() -> Self {
        Self { services: HashMap::new() }
    }

    pub fn register(&mut self, name: &str, action: impl Service + 'static) {
        self.services.insert(name.to_string(), Box::new(action));
    }

    pub async fn process(&self, service_name: &str, action_name: &str, data: &Value, db_conn: &DatabaseConnection) -> ReturnObject {
        match self.services.get(service_name) {
            Some(service) => service.process(action_name, data, db_conn).await,
            None => ReturnObject::set_code_and_message(100, format!("Service {} not found", service_name))
        }
    }
}
