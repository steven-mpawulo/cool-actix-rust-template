use std::pin::Pin;
use std::future::Future;
use std::collections::HashMap;
use serde_json::Value;
use sea_orm::{DatabaseConnection, EntityTrait};
use sea_orm::ActiveValue::Set;
use crate::action_registry::Service;
use crate::return_object::ReturnObject;
use crate::sample_model;

// our sample service
pub struct TestService;
impl Service for TestService {
    // we can have a match in here to handle different actions
    fn process<'a>(&'a self, _action: &'a str, _data: &'a Value, _db_conn: &'a DatabaseConnection) -> Pin<Box<dyn Future<Output = ReturnObject> + Send + 'a>> {
        Box::pin(async move {
            match _action {
                "sample" => TestService::test_me(_action, _data),
                "test_db" => TestService::test_db(_action, _data, _db_conn).await,
                _ => ReturnObject::set_code_and_message(100, format!("Action {} not found", _action)),
            }
        })
    }
}



// we can implement multiple actions in here
impl TestService {
    fn test_me(action: &str, _data: &Value) -> ReturnObject{
        ReturnObject {
            return_message: format!("Test action {} invoked", action),
            return_code: 0,
            return_data: HashMap::new(),
        }
    }

    async fn test_db(_action: &str, data: &Value, db_conn: &DatabaseConnection) -> ReturnObject {
        let name = data
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("Sample Name");

        let active_model = sample_model::ActiveModel {
            name: Set(name.to_owned()),
            ..Default::default()
        };

        let res = sample_model::Entity::insert(active_model)
            .exec(db_conn)
            .await;

        match res {
            Ok(insert_result) => ReturnObject::set_code_and_message(
                0,
                format!("Inserted ID: {}", insert_result.last_insert_id),
            ),
            Err(e) => ReturnObject::set_code_and_message(
                100,
                format!("Database error: {}", e),
            ),
        }
    }
}
