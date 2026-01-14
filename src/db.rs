use diesel::prelude::*;
use diesel::r2d2::ConnectionManager;
use diesel::r2d2::Pool;
use diesel::result::Error;
use std::thread;
use diesel::PgConnection;
use redis::Client as RedisClient;

pub type DbPool = Pool<ConnectionManager<PgConnection>>;

#[derive(Clone)]
pub struct AppState {
    pub db_pool: DbPool,
    pub redis_client: RedisClient,
}

pub fn get_connection_pool(db_url: &str) -> DbPool {
    let manager = ConnectionManager::<PgConnection>::new(db_url);
    Pool::builder()
        .build(manager)
        .expect("Could not build connection pool")
}

pub fn get_redis_client(redis_url: &str) -> RedisClient {
    RedisClient::open(redis_url)
        .expect("Could not create Redis client")
}

impl AppState {
    pub fn new(db_url: &str, redis_url: &str) -> Self {
        let db_pool = get_connection_pool(db_url);
        let redis_client = get_redis_client(redis_url);
        
        AppState {
            db_pool,
            redis_client,
        }
    }
}
