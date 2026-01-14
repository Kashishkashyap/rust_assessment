mod schema;
mod model;
mod db;
mod config;
mod handler;
mod error;
mod pagination;

use dotenvy::dotenv;
use std::env;

use actix_web::{web, App, HttpServer};
use db::{get_connection_pool, get_redis_client, DbPool};
use redis::Client as RedisClient;
use handler::configure_routes;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    let db_url = env::var("DATABASE_URL").expect("unable to find db url");
    let redis_url = env::var("REDIS_URL").expect("unable to find redis url");
    let port = env::var("PORT").expect("unable to find port no.");
    let host = env::var("HOST").expect("unable to find host");

    // Create separate database and Redis connections
    let db_pool = get_connection_pool(&db_url);
    let redis_client = get_redis_client(&redis_url);

    let bind_address = format!("{}:{}", host, port);
    println!("Starting server at http://{}", bind_address);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(db_pool.clone()))
            .app_data(web::Data::new(redis_client.clone()))
            .configure(configure_routes)
    })
    .bind(&bind_address)?
    .run()
    .await
}