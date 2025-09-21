use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CartStatus {
    Open,
    Completed,
    Cancelled,
}

impl std::fmt::Display for CartStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CartStatus::Open => write!(f, "open"),
            CartStatus::Completed => write!(f, "completed"),
            CartStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

impl std::str::FromStr for CartStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "open" => Ok(CartStatus::Open),
            "completed" => Ok(CartStatus::Completed),
            "cancelled" => Ok(CartStatus::Cancelled),
            _ => Err(format!("Invalid cart status: {}", s)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Cart {
    pub id: String,
    pub customer_name: Option<String>,
    pub customer_phone: Option<String>,
    pub status: String,
    pub total_cents: i64,
    pub created_at: String,
    pub updated_at: String,
    pub synced: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CartItem {
    pub id: String,
    pub cart_id: String,
    pub product_id: String,
    pub quantity: i64,
    pub unit_price_cents: i64,
    pub total_price_cents: i64,
    pub created_at: String,
    pub updated_at: String,
    pub synced: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateCartRequest {
    pub customer_name: Option<String>,
    pub customer_phone: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCartRequest {
    pub customer_name: Option<String>,
    pub customer_phone: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCartItemRequest {
    pub cart_id: String,
    pub product_id: String,
    pub quantity: i64,
    pub unit_price_cents: i64,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCartItemRequest {
    pub qty: Option<i64>,
    pub price_cents: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct CartResponse {
    pub id: String,
    pub customer_name: Option<String>,
    pub customer_phone: Option<String>,
    pub status: String,
    pub total_cents: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct CartItemResponse {
    pub id: String,
    pub cart_id: String,
    pub product_id: String,
    pub quantity: i64,
    pub unit_price_cents: i64,
    pub total_price_cents: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl From<Cart> for CartResponse {
    fn from(cart: Cart) -> Self {
        Self {
            id: cart.id,
            customer_name: cart.customer_name,
            customer_phone: cart.customer_phone,
            status: cart.status,
            total_cents: cart.total_cents,
            created_at: cart.created_at,
            updated_at: cart.updated_at,
        }
    }
}

impl From<CartItem> for CartItemResponse {
    fn from(item: CartItem) -> Self {
        Self {
            id: item.id,
            cart_id: item.cart_id,
            product_id: item.product_id,
            quantity: item.quantity,
            unit_price_cents: item.unit_price_cents,
            total_price_cents: item.total_price_cents,
            created_at: item.created_at,
            updated_at: item.updated_at,
        }
    }
}

impl Cart {
    pub fn new(request: CreateCartRequest) -> Self {
        let now = Utc::now().to_rfc3339();
        Self {
            id: Uuid::new_v4().to_string(),
            customer_name: request.customer_name,
            customer_phone: request.customer_phone,
            status: "active".to_string(),
            total_cents: 0,
            created_at: now.clone(),
            updated_at: now,
            synced: false,
        }
    }

    pub fn update(&mut self, request: UpdateCartRequest) {
        if let Some(customer_name) = request.customer_name {
            self.customer_name = Some(customer_name);
        }
        if let Some(customer_phone) = request.customer_phone {
            self.customer_phone = Some(customer_phone);
        }
        if let Some(status) = request.status {
            self.status = status;
        }
        self.updated_at = Utc::now().to_rfc3339();
        self.synced = false;
    }
}

impl CartItem {
    pub fn new(request: CreateCartItemRequest) -> Self {
        let now = Utc::now().to_rfc3339();
        let total_price = request.quantity as i64 * request.unit_price_cents;
        
        Self {
            id: Uuid::new_v4().to_string(),
            cart_id: request.cart_id,
            product_id: request.product_id,
            quantity: request.quantity,
            unit_price_cents: request.unit_price_cents,
            total_price_cents: total_price,
            created_at: now.clone(),
            updated_at: now,
            synced: false,
        }
    }
}