use crate::Store;
use crate::schema::User;
use uuid::Uuid;

impl Store{
    pub async fn create_user(&self,name:&str,email:&str,password:&str)->Result<User,sqlx::Error>{
        let user = sqlx::query_as::<_,User>(
            r#"
            INSERT INTO users(id,name,email,password)
            VALUES ($1,$2,$3,$4)
            RETURNING *
            "#,
        )
        .bind(Uuid::new_v4().to_string())
        .bind(name)
        .bind(email)
        .bind(password)
        .fetch_one(&self.pool)
        .await?;
    Ok(user)
    }
    
    pub async fn find_user(&self,email:&str,password:&str)->Result<User,sqlx::Error>{
        let user = sqlx::query_as::<_,User>(
            r#"
            SELECT * FROM users WHERE email=$1 AND password=$2
            "#
        )
        .bind(email)
        .bind(password)
        .fetch_one(&self.pool)
        .await?;
    Ok(user)

    }
}