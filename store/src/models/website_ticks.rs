use crate::schema::Website_ticks;
use uuid::Uuid;
use crate::store::Store;



impl Store{
    pub async fn create_website_tick(&self, website_id:&str,region_id:&str,status:&str,response_time:f32)->Result<Website_ticks,sqlx::Error>{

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
