use serde::{Serialize,Deserialize};

#[derive(Serialize,Deserialize)]
pub struct CreateWebsiteInput{

  pub url:String,
  pub user_id:String
}


#[derive(Serialize,Deserialize)]
pub struct SignupInput{
  pub name:String,
  pub email:String,
  pub password:String,
}
#[derive(Serialize,Deserialize)]
pub struct SigninInput{
    pub email:String,
    pub password:String
}

#[derive(Serialize,Deserialize)]
pub struct Region{
  pub name:String
}

#[derive(Serialize,Deserialize)]
pub struct WebsiteTick{
  pub responseTime:f64,
  pub status:String
  
}




