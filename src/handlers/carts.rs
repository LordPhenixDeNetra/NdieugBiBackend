use actix_web::{web, HttpResponse, Result};
use sqlx::SqlitePool;
use uuid::Uuid;
use crate::models::cart::{Cart, CartItem, CreateCartRequest, CreateCartItemRequest, UpdateCartRequest, CartResponse, CartItemResponse};

pub async fn get_carts(pool: web::Data<SqlitePool>) -> Result<HttpResponse> {
    match sqlx::query_as::<_, Cart>(
        "SELECT id, customer_name, customer_phone, status, total_cents, created_at, updated_at, synced FROM carts ORDER BY created_at DESC"
    )
    .fetch_all(pool.get_ref())
    .await
    {
        Ok(carts) => {
            let cart_responses: Vec<CartResponse> = carts.into_iter().map(|cart| cart.into()).collect();
            Ok(HttpResponse::Ok().json(cart_responses))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to fetch carts"))
        }
    }
}

pub async fn get_cart(path: web::Path<String>, pool: web::Data<SqlitePool>) -> Result<HttpResponse> {
    let cart_id = path.into_inner();
    
    match sqlx::query_as::<_, Cart>(
        "SELECT id, customer_name, customer_phone, status, total_cents, created_at, updated_at, synced FROM carts WHERE id = ?",
    )
    .bind(&cart_id)
    .fetch_optional(pool.get_ref())
    .await
    {
        Ok(Some(cart)) => {
            let cart_response: CartResponse = cart.into();
            Ok(HttpResponse::Ok().json(cart_response))
        }
        Ok(None) => Ok(HttpResponse::NotFound().json("Cart not found")),
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to fetch cart"))
        }
    }
}

pub async fn create_cart(request: web::Json<CreateCartRequest>, pool: web::Data<SqlitePool>) -> Result<HttpResponse> {
    let request = request.into_inner();
    let cart = Cart {
        id: Uuid::new_v4().to_string(),
        customer_name: request.customer_name,
        customer_phone: request.customer_phone,
        status: "active".to_string(),
        total_cents: 0,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
        synced: false,
    };

    let result = sqlx::query!(
        "INSERT INTO carts (id, customer_name, customer_phone, status, total_cents, created_at, updated_at, synced) 
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        cart.id,
        cart.customer_name,
        cart.customer_phone,
        cart.status,
        cart.total_cents,
        cart.created_at,
        cart.updated_at,
        cart.synced
    )
    .execute(pool.get_ref())
    .await;

    match result {
        Ok(_) => {
            let cart_response: CartResponse = cart.into();
            Ok(HttpResponse::Created().json(cart_response))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to create cart"))
        }
    }
}

pub async fn update_cart(pool: web::Data<SqlitePool>, path: web::Path<String>, request: web::Json<UpdateCartRequest>) -> Result<HttpResponse> {
    let cart_id = path.into_inner();
    
    // First, fetch the existing cart
    match sqlx::query_as::<_, Cart>(
        "SELECT id, customer_name, customer_phone, status, total_cents, created_at, updated_at, synced FROM carts WHERE id = ?",
    )
    .bind(&cart_id)
    .fetch_optional(pool.get_ref())
    .await
    {
        Ok(Some(mut cart)) => {
            // Update the cart with new data
            cart.update(request.into_inner());

            // Save the updated cart
            let result = sqlx::query!(
                "UPDATE carts SET customer_name = $2, customer_phone = $3, status = $4, updated_at = $5, synced = $6 
                 WHERE id = $1",
                cart.id,
                cart.customer_name,
                cart.customer_phone,
                cart.status,
                cart.updated_at,
                cart.synced
            )
            .execute(pool.get_ref())
            .await;

            match result {
                Ok(_) => {
                    let cart_response: CartResponse = cart.into();
                    Ok(HttpResponse::Ok().json(cart_response))
                }
                Err(e) => {
                    eprintln!("Database error: {}", e);
                    Ok(HttpResponse::InternalServerError().json("Failed to update cart"))
                }
            }
        }
        Ok(None) => Ok(HttpResponse::NotFound().json("Cart not found")),
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to fetch cart"))
        }
    }
}

pub async fn delete_cart(path: web::Path<String>, pool: web::Data<SqlitePool>) -> Result<HttpResponse> {
    let cart_id = path.into_inner();
    
    match sqlx::query!(
        "DELETE FROM carts WHERE id = $1",
        cart_id
    )
    .execute(pool.get_ref())
    .await
    {
        Ok(result) => {
            if result.rows_affected() > 0 {
                Ok(HttpResponse::NoContent().finish())
            } else {
                Ok(HttpResponse::NotFound().json("Cart not found"))
            }
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to delete cart"))
        }
    }
}

// Cart Items handlers
pub async fn get_cart_items(path: web::Path<String>, pool: web::Data<SqlitePool>) -> Result<HttpResponse> {
    let cart_id = path.into_inner();
    
    match sqlx::query_as::<_, CartItem>(
        "SELECT id, cart_id, product_id, quantity, unit_price_cents, total_price_cents, created_at, updated_at, synced 
         FROM cart_items WHERE cart_id = ? ORDER BY created_at DESC"
    )
    .bind(&cart_id)
    .fetch_all(pool.get_ref())
    .await
    {
        Ok(items) => {
            let item_responses: Vec<CartItemResponse> = items.into_iter().map(|item| item.into()).collect();
            Ok(HttpResponse::Ok().json(item_responses))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to fetch cart items"))
        }
    }
}

pub async fn add_cart_item(path: web::Path<String>, request: web::Json<CreateCartItemRequest>, pool: web::Data<SqlitePool>) -> Result<HttpResponse> {
    let cart_id = path.into_inner();
    let mut item_request = request.into_inner();
    item_request.cart_id = cart_id.clone();
    
    let cart_item = CartItem {
        id: Uuid::new_v4().to_string(),
        cart_id: cart_id.clone(),
        product_id: item_request.product_id.clone(),
        quantity: item_request.quantity,
        unit_price_cents: item_request.unit_price_cents,
        total_price_cents: item_request.quantity * item_request.unit_price_cents,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
        synced: false,
    };

    let result = sqlx::query!(
        "INSERT INTO cart_items (id, cart_id, product_id, quantity, unit_price_cents, total_price_cents, created_at, updated_at, synced) 
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        cart_item.id,
        cart_item.cart_id,
        cart_item.product_id,
        cart_item.quantity,
        cart_item.unit_price_cents,
        cart_item.total_price_cents,
        cart_item.created_at,
        cart_item.updated_at,
        cart_item.synced
    )
    .execute(pool.get_ref())
    .await;

    match result {
        Ok(_) => {
            // Update cart total
            update_cart_total(&cart_id, pool.get_ref()).await;
            
            let item_response: CartItemResponse = cart_item.into();
            Ok(HttpResponse::Created().json(item_response))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to add cart item"))
        }
    }
}

pub async fn remove_cart_item(path: web::Path<(String, String)>, pool: web::Data<SqlitePool>) -> Result<HttpResponse> {
    let (cart_id, item_id) = path.into_inner();
    
    match sqlx::query!(
        "DELETE FROM cart_items WHERE id = $1 AND cart_id = $2",
        item_id,
        cart_id
    )
    .execute(pool.get_ref())
    .await
    {
        Ok(result) => {
            if result.rows_affected() > 0 {
                // Update cart total
                update_cart_total(&cart_id, pool.get_ref()).await;
                Ok(HttpResponse::NoContent().finish())
            } else {
                Ok(HttpResponse::NotFound().json("Cart item not found"))
            }
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to remove cart item"))
        }
    }
}

pub async fn update_cart_total(cart_id: &str, pool: &SqlitePool) {
    let now = chrono::Utc::now().to_rfc3339();
    let _ = sqlx::query!(
        "UPDATE carts SET total_cents = (
            SELECT COALESCE(SUM(total_price_cents), 0) 
            FROM cart_items 
            WHERE cart_id = $1
        ), updated_at = $2, synced = false 
        WHERE id = $1",
        cart_id,
        now
    )
    .execute(pool)
    .await;
}