use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use super::{Product, Cart, CartItem, Invoice};

#[derive(Debug, Deserialize)]
pub struct PushChangesRequest {
    pub products: Option<Vec<Product>>,
    pub carts: Option<Vec<Cart>>,
    pub cart_items: Option<Vec<CartItem>>,
    pub invoices: Option<Vec<Invoice>>,
    pub last_sync: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct PushChangesResponse {
    pub success: bool,
    pub message: String,
    pub conflicts: Option<Vec<SyncConflict>>,
    pub sync_timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct PullChangesResponse {
    pub products: Vec<Product>,
    pub carts: Vec<Cart>,
    pub cart_items: Vec<CartItem>,
    pub invoices: Vec<Invoice>,
    pub sync_timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct SyncConflict {
    pub entity_type: String,
    pub entity_id: String,
    pub conflict_type: String,
    pub server_version: DateTime<Utc>,
    pub client_version: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct PullChangesQuery {
    pub since: Option<DateTime<Utc>>,
}

impl SyncConflict {
    pub fn new(
        entity_type: &str,
        entity_id: &str,
        conflict_type: &str,
        server_version: DateTime<Utc>,
        client_version: DateTime<Utc>,
    ) -> Self {
        Self {
            entity_type: entity_type.to_string(),
            entity_id: entity_id.to_string(),
            conflict_type: conflict_type.to_string(),
            server_version,
            client_version,
        }
    }
}