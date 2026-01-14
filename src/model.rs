use diesel::prelude::Insertable;
use serde::{Serialize, Deserialize};
use crate::schema::articles;
use diesel::Queryable;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, Queryable)]
pub struct Articles{
    pub id: i32,
    pub heading: String,
    pub description: String,
    pub image_url: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Insertable)]
#[diesel(table_name= articles)]
pub struct NewArticles{
    pub heading: String,
    pub description: String,
    pub image_url: String,
    pub status: String
}