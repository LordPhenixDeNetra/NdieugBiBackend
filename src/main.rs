use actix_web::{web, App, HttpServer, Result, HttpResponse, middleware::Logger};
use actix_cors::Cors;
use dotenv::dotenv;
use std::env;

mod models;
mod database;
mod handlers;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load environment variables
    dotenv().ok();
    
    // Initialize logger
    env_logger::init();
    
    // Create database connection pool
    let db_pool = database::create_connection_pool()
        .await
        .expect("Failed to create database connection pool");

    // Test database connection
    database::test_connection(&db_pool)
        .await
        .expect("Failed to connect to database");
    
    // Get server configuration from environment
    let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let bind_address = format!("{}:{}", host, port);
    
    println!("🚀 Starting NdieugBi Backend Server on {}", bind_address);
    
    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);
            
        App::new()
            .app_data(web::Data::new(db_pool.clone()))
            .wrap(cors)
            .wrap(Logger::default())
            .route("/", web::get().to(health_check))
            .route("/health", web::get().to(health_check))
            .route("/ws", web::get().to(handlers::websocket_handler))
            .route("/ws/info", web::get().to(handlers::websocket_info))
            .service(
                web::scope("/api/v1")
                    .route("/products", web::get().to(handlers::get_products))
                    .route("/products", web::post().to(handlers::create_product))
                    .route("/products/{id}", web::get().to(handlers::get_product))
                    .route("/products/{id}", web::put().to(handlers::update_product))
                    .route("/products/{id}", web::delete().to(handlers::delete_product))
                    .route("/carts", web::get().to(handlers::get_carts))
                    .route("/carts", web::post().to(handlers::create_cart))
                    .route("/carts/{id}", web::get().to(handlers::get_cart))
                    .route("/carts/{id}", web::put().to(handlers::update_cart))
                    .route("/carts/{id}", web::delete().to(handlers::delete_cart))
                    .route("/carts/{id}/items", web::get().to(handlers::get_cart_items))
                    .route("/carts/{id}/items", web::post().to(handlers::add_cart_item))
                    .route("/carts/{cart_id}/items/{item_id}", web::delete().to(handlers::remove_cart_item))
                    .route("/invoices", web::get().to(handlers::get_invoices))
                    .route("/invoices", web::post().to(handlers::create_invoice))
                    .route("/invoices/{id}", web::get().to(handlers::get_invoice))
                    .route("/invoices/{id}", web::put().to(handlers::update_invoice))
                    .route("/invoices/{id}", web::delete().to(handlers::delete_invoice))
                    .route("/invoices/{id}/pay", web::patch().to(handlers::mark_invoice_paid))
            )
    })
    .bind(&bind_address)?
    .run()
    .await
}

async fn health_check() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "ok",
        "message": "NdieugBi Backend is running",
        "version": "0.1.0"
    })))
}
