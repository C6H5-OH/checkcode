use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ClientMessage {
    #[serde(rename = "register")]
    Register { device_id: String, device_type: String },
    #[serde(rename = "pair")]
    Pair { pairing_code: String },
    #[serde(rename = "code")]
    Code { target_device: String, encrypted_payload: String },
    #[serde(rename = "ping")]
    Ping,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ServerMessage {
    #[serde(rename = "registered")]
    Registered { device_id: String },
    #[serde(rename = "paired")]
    Paired { partner_device: String },
    #[serde(rename = "code")]
    Code { from_device: String, encrypted_payload: String },
    #[serde(rename = "pong")]
    Pong,
    #[serde(rename = "error")]
    Error { message: String },
}
