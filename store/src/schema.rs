use serde::{Deserialize,Serialize};

#[derive(Serialize,Deserialize,sqlx::FromRow)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    
}
#[derive(Serialize,Deserialize,sqlx::FromRow)]
pub struct  Website{
    pub id:String,
    pub  userid:String,
    pub url:String,
    
}

#[derive(Serialize,Deserialize,sqlx::FromRow)]
pub struct Region{
    pub id:String,
    pub name:String,
}

#[derive(Serialize,Deserialize,sqlx::FromRow)]
pub struct Website_ticks{
    pub id:String,
    pub response_time:f64,
    pub status:String,
    pub region_id:String,
    pub website_id:String,


}