use actix_web::{get, post, web, HttpResponse, Responder};
use serde_json::Value;
use log::{info, error};
use sea_orm::DatabaseConnection;
use crate::return_object::ReturnObject;
use crate::action_registry::ServiceRegistry;

#[get("/api/v1")]
pub async fn ping_me () -> impl Responder {
    info!("Ping request received");
    let response = ReturnObject::set_code_and_message(0, "Server up and running".to_string());

    HttpResponse::Ok().json(response)
}

#[post("/api/v1")]
pub async fn start(data: web::Json<Value>, registry: web::Data<ServiceRegistry>, db_conn: web::Data<DatabaseConnection>) -> impl Responder {
    let data = data.into_inner();
    info!("Request: {:?}", data);

    // most of magic happens here
    let result: Result<ReturnObject, ReturnObject> = async {
        let service = check_for_service(&data)?;
        let action = check_for_action(&data)?;
        Ok(registry.process(service, action, &data, &db_conn).await)
    }.await;

    match result {
        Ok(return_object) => {
            info!("Response: OK - body: {}", return_object);
            HttpResponse::Ok().json(return_object)
        },
        Err(err) => {
            error!("Response: ERROR - {}", err);
            HttpResponse::Ok().json(err)
        }
    }
}

pub fn check_for_action(data: &Value) -> Result<&str, ReturnObject> {
    let action = data.get("action")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ReturnObject::set_code_and_message(100, "Missing 'action' field".to_string()))?;
    Ok(action)
}

pub fn check_for_service(data: &Value) -> Result<&str, ReturnObject> {
    let service = data.get("service")
        .and_then(|v | v.as_str())
        .ok_or_else(|| ReturnObject::set_code_and_message(100, "Missing 'service' field".to_string()))?;
    Ok(service)
}
