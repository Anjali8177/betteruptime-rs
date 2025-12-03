use crate::Store;
use crate::models::website;
use crate::schema::{Website};
use uuid::Uuid;
 
impl Store  {
    

    pub async  fn create_website(&self,userid:&str,url:&str)->Result<Website,sqlx::Error>{
        let  website=sqlx::query_as::<_,Website>(
            r#"
            INSERT INTO websites (id,userid,url)
            VALUES($1,$2,$3)
            RETURNING *
            "#
        )
        .bind(Uuid::new_v4().to_string())
        .bind(userid)
        .bind(url)
        .fetch_one(&self.pool)
        .await?;
        Ok(website)
    }

    pub async fn get_website(&self,website_id:&str)->Result<Website,sqlx::Error>{
        let website=sqlx::query_as::<_,Website>(
            r#"
            SELECT * FROM websites WHERE id=$1

            "#
        )
        .bind(website_id)
        .fetch_one(&self.pool)
        .await?;
        Ok(website)
    }
    pub async fn get_websites(&self)->Result<Vec<Website>,sqlx::Error>{

           let websites = sqlx::query_as::<_, Website>(
        "SELECT id, url, status FROM websites"
       )
       .fetch_all(&self.pool)
       .await?;
        Ok(websites)

    }

    pub async  fn update_website_url(&self,id:String,url:String)->Result<Website,sqlx::Error>{
        let website=sqlx::query_as::<_,Website>(
            r#"
            UPDATE websites SET 
            url=$2 WHERE id=$1
            RETURNING *
            "#
        )
        .bind(id)
        .bind(url)
        .fetch_one(&self.pool)
        .await?;
    Ok(website)
    }

    pub async fn delete_website(&self,website_id:String)->Result<Website,sqlx::Error>{
        let website=sqlx::query_as::<_,Website>(
            r#"
            DELETE FROM websites WHERE id=$1
            "#
        )
        .bind(website_id)
        .fetch_one(&self.pool)
        .await?;
         Ok(website)
    }
    

}


use crate::schema::Website_ticks;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WebStatus {
    Active,
    Inactive,
    Pending,
}



impl Store{
    pub async fn create_website_tick(&self, website_id:&str,region_id:&str,status:&str,response_time:f64)->Result<Website_ticks,sqlx::Error>{

        let tick=sqlx::query_as::<_,Website_ticks>(
            r#"
            INSERT INTO website_ticks (id,website_id,region_id,status,response_time)
            VALUES($1,$2,$3, $4,$5)
            RETURNING *
            "#
        )
        .bind(Uuid::new_v4().to_string())
        .bind(website_id)
        .bind(region_id)
        .bind(status)
        .bind(response_time)
        .fetch_one(&self.pool)
        .await?;
        Ok(tick)
    }


   pub async fn update_tick(&self,id:&str, website_id:&str,region_id:&str,status:&str,response_time:f32)->Result<Website_ticks,sqlx::Error>{

        let tick=sqlx::query_as::<_,Website_ticks>(
            r#"
             UPDATE website_ticks SET status=$1,response_time=$2 
             WHERE website_id=$3 AND region_id=$4
             RETURNING *
            "#
        )
        .bind(status)
        .bind(response_time)
        .bind(website_id)
        .bind(region_id)
        .fetch_one(&self.pool)
        .await?;
        Ok(tick)
    }

    

}
