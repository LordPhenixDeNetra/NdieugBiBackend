use actix_web::{web, HttpResponse, Result};
use sqlx::SqlitePool;
use uuid::Uuid;
use crate::models::product::{Product, CreateProductRequest, UpdateProductRequest, ProductResponse};

pub async fn get_products(pool: web::Data<SqlitePool>) -> Result<HttpResponse> {
    match sqlx::query_as::<_, Product>("SELECT * FROM products ORDER BY created_at DESC")
        .fetch_all(pool.get_ref())
        .await
    {
        Ok(products) => {
            let responses: Vec<ProductResponse> = products.into_iter().map(|p| p.into()).collect();
            Ok(HttpResponse::Ok().json(responses))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch products"
            })))
        }
    }
}

pub async fn get_product(
    path: web::Path<String>,
    pool: web::Data<SqlitePool>,
) -> Result<HttpResponse> {
    let product_id = path.into_inner();

    match sqlx::query_as::<_, Product>("SELECT * FROM products WHERE id = ?")
        .bind(&product_id)
        .fetch_optional(pool.get_ref())
        .await
    {
        Ok(Some(product)) => {
            let response: ProductResponse = product.into();
            Ok(HttpResponse::Ok().json(response))
        }
        Ok(None) => Ok(HttpResponse::NotFound().json(serde_json::json!({
            "error": "Product not found"
        }))),
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch product"
            })))
        }
    }
}

pub async fn create_product(
    pool: web::Data<SqlitePool>,
    request: web::Json<CreateProductRequest>,
) -> Result<HttpResponse> {
    let request = request.into_inner();
    let product = Product {
        id: Uuid::new_v4().to_string(),
        name: request.name,
        description: request.description,
        price_cents: request.price_cents,
        stock_quantity: request.stock_quantity.unwrap_or(0),
        barcode: request.barcode,
        category: request.category,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
        synced: false,
    };

    let result = sqlx::query!(
        "INSERT INTO products (id, name, description, price_cents, stock_quantity, barcode, category, created_at, updated_at, synced) 
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        product.id,
        product.name,
        product.description,
        product.price_cents,
        product.stock_quantity,
        product.barcode,
        product.category,
        product.created_at,
        product.updated_at,
        product.synced
    )
    .execute(pool.get_ref())
    .await;

    match result
    {
        Ok(_) => {
            let response: ProductResponse = product.into();
            Ok(HttpResponse::Created().json(response))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            if e.to_string().contains("UNIQUE constraint failed") {
                Ok(HttpResponse::Conflict().json(serde_json::json!({
                    "error": "Product with this barcode already exists"
                })))
            } else {
                Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "Failed to create product"
                })))
            }
        }
    }
}

pub async fn update_product(
    pool: web::Data<SqlitePool>,
    path: web::Path<String>,
    request: web::Json<UpdateProductRequest>,
) -> Result<HttpResponse> {
    let product_id = path.into_inner();

    // First, fetch the existing product
    match sqlx::query_as::<_, Product>("SELECT * FROM products WHERE id = ?")
        .bind(&product_id)
        .fetch_optional(pool.get_ref())
        .await
    {
        Ok(Some(mut product)) => {
            // Update the product
            product.update(request.into_inner());

            // Save the updated product
            let result = sqlx::query!(
                "UPDATE products SET name = $2, description = $3, price_cents = $4, barcode = $5, stock_quantity = $6, category = $7, updated_at = $8, synced = false WHERE id = $1",
                product_id,
                product.name,
                product.description,
                product.price_cents,
                product.barcode,
                product.stock_quantity,
                product.category,
                product.updated_at
            )
            .execute(pool.get_ref())
            .await;
            match result
            {
                Ok(_) => {
                    let response: ProductResponse = product.into();
                    Ok(HttpResponse::Ok().json(response))
                }
                Err(e) => {
                    eprintln!("Database error: {}", e);
                    if e.to_string().contains("UNIQUE constraint failed") {
                        Ok(HttpResponse::Conflict().json(serde_json::json!({
                            "error": "Product with this barcode already exists"
                        })))
                    } else {
                        Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                            "error": "Failed to update product"
                        })))
                    }
                }
            }
        }
        Ok(None) => Ok(HttpResponse::NotFound().json(serde_json::json!({
            "error": "Product not found"
        }))),
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch product"
            })))
        }
    }
}

pub async fn delete_product(
    pool: web::Data<SqlitePool>,
    path: web::Path<String>,
) -> Result<HttpResponse> {
    let product_id = path.into_inner();

    match sqlx::query("DELETE FROM products WHERE id = ?")
        .bind(&product_id)
        .execute(pool.get_ref())
        .await
    {
        Ok(result) => {
            if result.rows_affected() > 0 {
                Ok(HttpResponse::NoContent().finish())
            } else {
                Ok(HttpResponse::NotFound().json(serde_json::json!({
                    "error": "Product not found"
                })))
            }
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to delete product"
            })))
        }
    }
}