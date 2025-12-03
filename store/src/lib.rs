use sqlx::{Pool,Postgres, postgres::PgPoolOptions};
use serde::{Deserialize,Serialize};
use uuid::Uuid;
use chrono::{DateTime,Utc};
pub mod schema;
pub mod store;
pub mod config;

pub mod models;
#[derive(Debug, Clone)]
pub struct Store{
    pub pool: Pool<Postgres>,
}

impl Store{
   pub async fn new(database_url:&str)->Result<Self,sqlx::Error>{
    let pool=PgPoolOptions::new()
    .max_connections(5)
    .connect(database_url)
    .await?;
    Ok(Self{pool})
   }
}


