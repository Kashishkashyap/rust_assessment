use crate::db::DbPool;
use redis::Client;

pub struct Settings{
    pool: DbPool,
    redis: Client
}