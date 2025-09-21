use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::Utc;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Invoice {
    pub id: String,
    pub invoice_number: String,
    pub cart_id: String,
    pub customer_name: Option<String>,
    pub customer_phone: Option<String>,
    pub total_cents: i64,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
    pub synced: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateInvoiceRequest {
    pub cart_id: String,
    pub customer_name: Option<String>,
    pub customer_phone: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateInvoiceRequest {
    pub customer_name: Option<String>,
    pub customer_phone: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct InvoiceResponse {
    pub id: String,
    pub invoice_number: String,
    pub cart_id: String,
    pub customer_name: Option<String>,
    pub customer_phone: Option<String>,
    pub total_cents: i64,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<Invoice> for InvoiceResponse {
    fn from(invoice: Invoice) -> Self {
        Self {
            id: invoice.id,
            invoice_number: invoice.invoice_number,
            cart_id: invoice.cart_id,
            customer_name: invoice.customer_name,
            customer_phone: invoice.customer_phone,
            total_cents: invoice.total_cents,
            status: invoice.status,
            created_at: invoice.created_at,
            updated_at: invoice.updated_at,
        }
    }
}

impl Invoice {
    pub fn new(request: CreateInvoiceRequest, cart_total: i64) -> Self {
        let now = Utc::now().to_rfc3339();
        let invoice_number = Self::generate_invoice_number();
        
        Self {
            id: Uuid::new_v4().to_string(),
            invoice_number,
            cart_id: request.cart_id,
            customer_name: request.customer_name,
            customer_phone: request.customer_phone,
            total_cents: cart_total,
            status: "pending".to_string(),
            created_at: now.clone(),
            updated_at: now,
            synced: false,
        }
    }

    pub fn update(&mut self, request: UpdateInvoiceRequest) {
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
    }

    pub fn mark_as_paid(&mut self) {
        self.status = "paid".to_string();
        self.updated_at = Utc::now().to_rfc3339();
    }

    fn generate_invoice_number() -> String {
        let now = Utc::now();
        format!("INV-{}-{}", now.format("%Y%m%d"), Uuid::new_v4().to_string()[..8].to_uppercase())
    }
}