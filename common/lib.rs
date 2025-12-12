use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorData {
    pub id: u32,
    pub value: f64,
}
