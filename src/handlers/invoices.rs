use actix_web::{web, HttpResponse, Result};
use sqlx::SqlitePool;
use crate::models::invoice::{Invoice, CreateInvoiceRequest, UpdateInvoiceRequest, InvoiceResponse};

// Get all invoices
pub async fn get_invoices(pool: web::Data<SqlitePool>) -> Result<HttpResponse> {
    match sqlx::query_as::<_, Invoice>(
        "SELECT id, invoice_number, cart_id, customer_name, customer_phone, total_cents, status, created_at, updated_at, synced FROM invoices ORDER BY created_at DESC"
    )
    .fetch_all(pool.get_ref())
    .await
    {
        Ok(invoices) => {
            let responses: Vec<InvoiceResponse> = invoices.into_iter().map(|invoice| invoice.into()).collect();
            Ok(HttpResponse::Ok().json(responses))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to fetch invoices"))
        }
    }
}

// Get a specific invoice by ID
pub async fn get_invoice(
    pool: web::Data<SqlitePool>,
    path: web::Path<String>,
) -> Result<HttpResponse> {
    let invoice_id = path.into_inner();
    
    match sqlx::query_as::<_, Invoice>(
        "SELECT id, invoice_number, cart_id, customer_name, customer_phone, total_cents, status, created_at, updated_at, synced FROM invoices WHERE id = ?"
    )
    .bind(&invoice_id)
    .fetch_optional(pool.get_ref())
    .await
    {
        Ok(Some(invoice)) => {
            let response: InvoiceResponse = invoice.into();
            Ok(HttpResponse::Ok().json(response))
        }
        Ok(None) => Ok(HttpResponse::NotFound().json("Invoice not found")),
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to fetch invoice"))
        }
    }
}

// Create a new invoice
pub async fn create_invoice(
    pool: web::Data<SqlitePool>,
    request: web::Json<CreateInvoiceRequest>,
) -> Result<HttpResponse> {
    // First, get the cart total
    let cart_total = match sqlx::query_scalar::<_, i64>(
        "SELECT total_cents FROM carts WHERE id = ?"
    )
    .bind(&request.cart_id)
    .fetch_optional(pool.get_ref())
    .await
    {
        Ok(Some(total)) => total,
        Ok(None) => return Ok(HttpResponse::BadRequest().json("Cart not found")),
        Err(e) => {
            eprintln!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json("Failed to fetch cart"));
        }
    };

    // Create the invoice
    let invoice = Invoice::new(request.into_inner(), cart_total);

    // Insert into database
    let result = sqlx::query!(
        "INSERT INTO invoices (id, invoice_number, cart_id, customer_name, customer_phone, total_cents, status, created_at, updated_at, synced) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        invoice.id,
        invoice.invoice_number,
        invoice.cart_id,
        invoice.customer_name,
        invoice.customer_phone,
        invoice.total_cents,
        invoice.status,
        invoice.created_at,
        invoice.updated_at,
        invoice.synced
    )
    .execute(pool.get_ref())
    .await;

    match result {
        Ok(_) => {
            let response: InvoiceResponse = invoice.into();
            Ok(HttpResponse::Created().json(response))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to create invoice"))
        }
    }
}

// Update an existing invoice
pub async fn update_invoice(
    pool: web::Data<SqlitePool>,
    path: web::Path<String>,
    request: web::Json<UpdateInvoiceRequest>,
) -> Result<HttpResponse> {
    let invoice_id = path.into_inner();

    // First, fetch the existing invoice
    match sqlx::query_as::<_, Invoice>(
        "SELECT id, invoice_number, cart_id, customer_name, customer_phone, total_cents, status, created_at, updated_at, synced FROM invoices WHERE id = ?"
    )
    .bind(&invoice_id)
    .fetch_optional(pool.get_ref())
    .await
    {
        Ok(Some(mut invoice)) => {
            // Update the invoice
            invoice.update(request.into_inner());

            // Save to database
            let result = sqlx::query!(
                "UPDATE invoices SET customer_name = ?, customer_phone = ?, status = ?, updated_at = ? WHERE id = ?",
                invoice.customer_name,
                invoice.customer_phone,
                invoice.status,
                invoice.updated_at,
                invoice_id
            )
            .execute(pool.get_ref())
            .await;

            match result {
                Ok(_) => {
                    let response: InvoiceResponse = invoice.into();
                    Ok(HttpResponse::Ok().json(response))
                }
                Err(e) => {
                    eprintln!("Database error: {}", e);
                    Ok(HttpResponse::InternalServerError().json("Failed to update invoice"))
                }
            }
        }
        Ok(None) => Ok(HttpResponse::NotFound().json("Invoice not found")),
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to fetch invoice"))
        }
    }
}

// Delete an invoice
pub async fn delete_invoice(
    pool: web::Data<SqlitePool>,
    path: web::Path<String>,
) -> Result<HttpResponse> {
    let invoice_id = path.into_inner();

    match sqlx::query!(
        "DELETE FROM invoices WHERE id = ?",
        invoice_id
    )
    .execute(pool.get_ref())
    .await
    {
        Ok(result) => {
            if result.rows_affected() > 0 {
                Ok(HttpResponse::NoContent().finish())
            } else {
                Ok(HttpResponse::NotFound().json("Invoice not found"))
            }
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to delete invoice"))
        }
    }
}

// Mark invoice as paid
pub async fn mark_invoice_paid(
    pool: web::Data<SqlitePool>,
    path: web::Path<String>,
) -> Result<HttpResponse> {
    let invoice_id = path.into_inner();

    // First, fetch the existing invoice
    match sqlx::query_as::<_, Invoice>(
        "SELECT id, invoice_number, cart_id, customer_name, customer_phone, total_cents, status, created_at, updated_at, synced FROM invoices WHERE id = ?"
    )
    .bind(&invoice_id)
    .fetch_optional(pool.get_ref())
    .await
    {
        Ok(Some(mut invoice)) => {
            // Mark as paid
            invoice.mark_as_paid();

            // Save to database
            let result = sqlx::query!(
                "UPDATE invoices SET status = ?, updated_at = ? WHERE id = ?",
                invoice.status,
                invoice.updated_at,
                invoice_id
            )
            .execute(pool.get_ref())
            .await;

            match result {
                Ok(_) => {
                    let response: InvoiceResponse = invoice.into();
                    Ok(HttpResponse::Ok().json(response))
                }
                Err(e) => {
                    eprintln!("Database error: {}", e);
                    Ok(HttpResponse::InternalServerError().json("Failed to mark invoice as paid"))
                }
            }
        }
        Ok(None) => Ok(HttpResponse::NotFound().json("Invoice not found")),
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to fetch invoice"))
        }
    }
}