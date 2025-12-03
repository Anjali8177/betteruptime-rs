use uuid::Uuid;

use crate::{Store, schema::Region};


impl Store{

    pub async fn add_region(&self,name:&str)->Result<Region,sqlx::Error>
    {

        let region=sqlx::query_as::<_,Region>(
            r#"
            INSERT INTO regions (id,name) VALUES ($1,$2)
            RETURNING *
            "#
        )
        .bind(Uuid::new_v4().to_string())
        .bind(name)
        .fetch_one(&self.pool)
        .await?;
        

     Ok(region)
    }

    pub async fn update_region(&self,id:&str,name:&str)->Result<Region,sqlx::Error>{
        let region=sqlx::query_as::<_,Region>(
            r#"
            UPDATE regions SET name=$2
            WHERE id=$1
            RETURNING *
            "#
        )
        .bind(id)
        .bind(name)
        .fetch_one(&self.pool)
        .await?;

      Ok(region)


    }
    pub async fn get_regions(&self)->Result<Vec<Region>,sqlx::Error>{
        let regions =sqlx::query_as::<_,Region>(

            "SELECT id, name, website_ticks FROM regions" 
        )
        .fetch_all(&self.pool)
        .await?;
         Ok(regions)
    }
    pub async fn get_region(&self,id:&str)->Result<Region,sqlx::Error>{
        let region=sqlx::query_as::<_,Region>(
            r#"
            SELECT * FROM regions WHERE id=$1
            RETURNING *
            "#
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;
         Ok(region)
    }

    pub async fn delete_region(&self,id:&str)->Result<Region,sqlx::Error>{
        let region=sqlx::query_as::<_,Region>(
            r#"
            DELETE FROM regions WHERE id=$1
            "#
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;
        Ok(region)
    }

}