use std::collections::HashMap;
use serde_json::Value;
use serde::Serialize;

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ReturnObject {
    pub return_message: String,
    pub return_code: u32,
    pub return_data: HashMap<String, Value>,
}

impl ReturnObject {
    pub fn set_code_and_message(code: u32, message: String) -> Self {
        Self {
            return_message: message,
            return_code: code,
            return_data: HashMap::new(),
        }
       
    }
    
    pub fn set_code_message_and_data(code: u32, message: String, data: HashMap<String, Value>) -> Self{
       Self {
           return_message: message,
           return_code: code,
           return_data: data    
       }
    }
}

impl std::fmt::Display for ReturnObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Code: {}, Message: {}", self.return_code, self.return_message)
    }
}
