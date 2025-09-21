use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub price_cents: i64,
    pub stock_quantity: i64,
    pub barcode: Option<String>,
    pub category: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub synced: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateProductRequest {
    pub name: String,
    pub description: Option<String>,
    pub price_cents: i64,
    pub stock_quantity: Option<i64>,
    pub barcode: Option<String>,
    pub category: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProductRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub price_cents: Option<i64>,
    pub stock_quantity: Option<i64>,
    pub barcode: Option<String>,
    pub category: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ProductResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub price_cents: i64,
    pub stock_quantity: i64,
    pub barcode: Option<String>,
    pub category: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<Product> for ProductResponse {
    fn from(product: Product) -> Self {
        Self {
            id: product.id,
            name: product.name,
            description: product.description,
            price_cents: product.price_cents,
            stock_quantity: product.stock_quantity,
            barcode: product.barcode,
            category: product.category,
            created_at: product.created_at,
            updated_at: product.updated_at,
        }
    }
}

impl Product {
    pub fn new(request: CreateProductRequest) -> Self {
        let now = Utc::now().to_rfc3339();
        Self {
            id: Uuid::new_v4().to_string(),
            name: request.name,
            description: request.description,
            price_cents: request.price_cents,
            stock_quantity: request.stock_quantity.unwrap_or(0),
            barcode: request.barcode,
            category: request.category,
            created_at: now.clone(),
            updated_at: now,
            synced: false,
        }
    }

    pub fn update(&mut self, request: UpdateProductRequest) {
        if let Some(name) = request.name {
            self.name = name;
        }
        if let Some(description) = request.description {
            self.description = Some(description);
        }
        if let Some(price_cents) = request.price_cents {
            self.price_cents = price_cents;
        }
        if let Some(stock_quantity) = request.stock_quantity {
            self.stock_quantity = stock_quantity;
        }
        if let Some(barcode) = request.barcode {
            self.barcode = Some(barcode);
        }
        if let Some(category) = request.category {
            self.category = Some(category);
        }
        self.updated_at = Utc::now().to_rfc3339();
    }
}