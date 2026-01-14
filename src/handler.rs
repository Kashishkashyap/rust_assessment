use actix_web::{get, post, put, web, HttpResponse, Responder, Result};
use crate::db::DbPool;
use crate::model::{Articles, NewArticles};
use crate::schema::articles::dsl::*;
use crate::error::ApiError;
use crate::pagination::{Pagination, PaginationQuery, PaginatedResponse};
use diesel::prelude::*;
use redis::{Client as RedisClient, Commands};
use serde_json;
use std::time::Instant;

#[get("/health")]
async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "ok",
        "message": "Service is healthy"
    }))
}

async fn get_article_from_cache(redis_client: &RedisClient, article_id: i32) -> Result<Option<Articles>, ApiError> {
    let mut conn = redis_client.get_connection()?;
    
    let cache_key = format!("article:{}", article_id);
    let cached_data: Option<String> = conn.get(&cache_key)?;
    
    if let Some(data) = cached_data {
        let article: Articles = serde_json::from_str(&data)?;
        Ok(Some(article))
    } else {
        Ok(None)
    }
}

async fn get_article_from_db(db_pool: &DbPool, article_id: i32) -> Result<Articles, ApiError> {
    let mut conn = db_pool.get()?;
    
    let article = articles
        .filter(id.eq(article_id))
        .first::<Articles>(&mut conn)?;
    
    Ok(article)
}

async fn cache_article(redis_client: &RedisClient, article_id: i32, article: &Articles) -> Result<(), ApiError> {
    let mut conn = redis_client.get_connection()?;
    
    let cache_key = format!("article:{}", article_id);
    let serialized = serde_json::to_string(article)?;
    
    let _: () = conn.set_ex(&cache_key, serialized, 3600)?;
    
    Ok(())
}

async fn invalidate_article_cache(redis_client: &RedisClient, article_id: i32) -> Result<(), ApiError> {
    let mut conn = redis_client.get_connection()?;
    
    let cache_key = format!("article:{}", article_id);
    let _: () = conn.del(&cache_key)?;
    
    Ok(())
}

async fn invalidate_all_articles_cache(redis_client: &RedisClient) -> Result<(), ApiError> {
    let mut conn = redis_client.get_connection()?;
    
    let pattern = "article:*";
    let keys: Vec<String> = conn.keys(pattern)?;
    
    if !keys.is_empty() {
        let _: () = conn.del(&keys)?;
    }
    
    Ok(())
}

async fn get_all_articles_from_cache(redis_client: &RedisClient) -> Result<Option<Vec<Articles>>, ApiError> {
    let mut conn = redis_client.get_connection()?;
    
    let cache_key = "articles:all:v1";
    let cached_data: Option<String> = conn.get(cache_key)?;
    
    if let Some(data) = cached_data {
        let articles_list: Vec<Articles> = serde_json::from_str(&data)?;
        Ok(Some(articles_list))
    } else {
        Ok(None)
    }
}

async fn get_paginated_articles_from_cache(redis_client: &RedisClient, pagination: &Pagination) -> Result<Option<(Vec<Articles>, i64)>, ApiError> {
    let mut conn = redis_client.get_connection()?;
    
    let cache_key = pagination.create_cache_key();
    let cached_data: Option<String> = conn.get(&cache_key)?;
    
    if let Some(data) = cached_data {
        let cached_result: (Vec<Articles>, i64) = serde_json::from_str(&data)?;
        Ok(Some(cached_result))
    } else {
        Ok(None)
    }
}

async fn get_all_articles_from_db(db_pool: &DbPool) -> Result<Vec<Articles>, ApiError> {
    // Simulate database latency (300-500ms)
    tokio::time::sleep(tokio::time::Duration::from_millis(400)).await;
    
    let mut conn = db_pool.get()?;
    
    let articles_list = articles
        .load::<Articles>(&mut conn)?;
    
    Ok(articles_list)
}

async fn get_paginated_articles_from_db(db_pool: &DbPool, pagination: &Pagination) -> Result<(Vec<Articles>, i64), ApiError> {
    // Simulate database latency (300-500ms)
    tokio::time::sleep(tokio::time::Duration::from_millis(400)).await;
    
    let mut conn = db_pool.get()?;
    
    // Get total count
    let total_count: i64 = articles.count().get_result(&mut conn)?;
    
    // Get paginated articles
    let articles_list = articles
        .limit(pagination.limit)
        .offset(pagination.offset)
        .load::<Articles>(&mut conn)?;
    
    Ok((articles_list, total_count))
}

async fn cache_all_articles(redis_client: &RedisClient, articles_list: &Vec<Articles>) -> Result<(), ApiError> {
    let mut conn = redis_client.get_connection()?;
    
    let cache_key = "articles:all:v1";
    let serialized = serde_json::to_string(articles_list)?;
    
    let _: () = conn.set_ex(cache_key, serialized, 3600)?;
    
    Ok(())
}

async fn cache_paginated_articles(redis_client: &RedisClient, pagination: &Pagination, articles_data: &(Vec<Articles>, i64)) -> Result<(), ApiError> {
    let mut conn = redis_client.get_connection()?;
    
    let cache_key = pagination.create_cache_key();
    let serialized = serde_json::to_string(articles_data)?;
    
    let _: () = conn.set_ex(&cache_key, serialized, 3600)?;
    
    Ok(())
}

async fn invalidate_all_articles_cache_v1(redis_client: &RedisClient) -> Result<(), ApiError> {
    let mut conn = redis_client.get_connection()?;
    
    // Delete the specific cache key for all articles
    let _: () = conn.del("articles:all:v1")?;
    
    // Also delete all paginated cache entries
    let pattern = "articles:page:*";
    let keys: Vec<String> = conn.keys(pattern)?;
    
    if !keys.is_empty() {
        let _: () = conn.del(&keys)?;
    }
    
    Ok(())
}

#[get("/articles")]
async fn get_all_articles(
    query: web::Query<PaginationQuery>,
    db_pool: web::Data<DbPool>,
    redis_client: web::Data<RedisClient>,
) -> Result<HttpResponse, ApiError> {
    let start_time = Instant::now();
    let pagination = Pagination::new(query.into_inner());
    
    // First, try to get from Redis cache
    match get_paginated_articles_from_cache(&redis_client, &pagination).await {
        Ok(Some((articles_list, total_count))) => {
            let duration = start_time.elapsed();
            let pagination_info = pagination.create_info(total_count);
            let response = PaginatedResponse::new(
                articles_list,
                pagination_info,
                "cache",
                duration.as_millis(),
            );
            return Ok(HttpResponse::Ok().json(response));
        }
        Ok(None) => {
            // Not found in cache, continue to database
        }
        Err(e) => {
            eprintln!("Redis cache error: {}", e);
            // Continue to database on cache error
        }
    }
    
    // Fetch from database
    let (articles_list, total_count) = get_paginated_articles_from_db(&db_pool, &pagination).await?;
    
    // Cache the result for future requests
    if let Err(e) = cache_paginated_articles(&redis_client, &pagination, &(articles_list.clone(), total_count)).await {
        eprintln!("Failed to cache articles: {}", e);
        // Continue even if caching fails
    }
    
    let duration = start_time.elapsed();
    let pagination_info = pagination.create_info(total_count);
    let response = PaginatedResponse::new(
        articles_list,
        pagination_info,
        "database",
        duration.as_millis(),
    );
    
    Ok(HttpResponse::Ok().json(response))
}

#[get("/article/{id}")]
async fn get_article(
    path: web::Path<i32>,
    db_pool: web::Data<DbPool>,
    redis_client: web::Data<RedisClient>,
) -> Result<HttpResponse, ApiError> {
    let article_id = path.into_inner();
    
    // First, try to get from Redis cache
    match get_article_from_cache(&redis_client, article_id).await {
        Ok(Some(article)) => {
            return Ok(HttpResponse::Ok().json(serde_json::json!({
                "status": "success",
                "source": "cache",
                "data": article
            })));
        }
        Ok(None) => {
            // Not found in cache, continue to database
        }
        Err(e) => {
            eprintln!("Redis cache error: {}", e);
            // Continue to database on cache error
        }
    }
    
    // Fetch from database
    let article = get_article_from_db(&db_pool, article_id).await?;
    
    // Cache the result for future requests
    if let Err(e) = cache_article(&redis_client, article_id, &article).await {
        eprintln!("Failed to cache article: {}", e);
        // Continue even if caching fails
    }
    
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "success",
        "source": "database",
        "data": article
    })))
}

#[post("/articles")]
async fn create_article(
    new_article: web::Json<NewArticles>,
    db_pool: web::Data<DbPool>,
    redis_client: web::Data<RedisClient>,
) -> Result<HttpResponse, ApiError> {
    let mut conn = db_pool.get()?;
    
    let article = diesel::insert_into(articles)
        .values(&new_article.into_inner())
        .get_result::<Articles>(&mut conn)?;
    
    // Invalidate all article caches since we created a new one
    if let Err(e) = invalidate_all_articles_cache_v1(&redis_client).await {
        eprintln!("Failed to invalidate cache: {}", e);
    }
    
    Ok(HttpResponse::Created().json(serde_json::json!({
        "status": "success",
        "message": "Article created successfully",
        "data": article
    })))
}

#[put("/articles/{id}")]
async fn update_article(
    path: web::Path<i32>,
    updated_article: web::Json<NewArticles>,
    db_pool: web::Data<DbPool>,
    redis_client: web::Data<RedisClient>,
) -> Result<HttpResponse, ApiError> {
    let article_id = path.into_inner();
    let mut conn = db_pool.get()?;
    
    let update_data = updated_article.into_inner();
    let article = diesel::update(articles.filter(id.eq(article_id)))
        .set((
            heading.eq(&update_data.heading),
            description.eq(&update_data.description),
            image_url.eq(&update_data.image_url),
            status.eq(&update_data.status),
        ))
        .get_result::<Articles>(&mut conn)?;
    
    // Invalidate the specific article cache and all articles cache
    if let Err(e) = invalidate_article_cache(&redis_client, article_id).await {
        eprintln!("Failed to invalidate article cache: {}", e);
    }
    if let Err(e) = invalidate_all_articles_cache_v1(&redis_client).await {
        eprintln!("Failed to invalidate all articles cache: {}", e);
    }
    
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "success",
        "message": "Article updated successfully",
        "data": article
    })))
}

#[post("/cache/articles/invalidate")]
async fn invalidate_cache(
    redis_client: web::Data<RedisClient>,
) -> Result<HttpResponse, ApiError> {
    invalidate_all_articles_cache_v1(&redis_client).await?;
    
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "success",
        "message": "Cache invalidated successfully"
    })))
}

pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(health_check)
       .service(get_all_articles)
       .service(get_article)
       .service(create_article)
       .service(update_article)
       .service(invalidate_cache);
}