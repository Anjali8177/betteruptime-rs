use serde::{Deserialize,Serialize};
use uuid::Uuid;

#[derive(Serialize,Deserialize)]
pub struct  CreateWebsiteOutput{
    pub id:String
}

#[derive(Serialize,Deserialize)]
pub struct  SignupOutput{
    pub user_id:String,
    pub message:String
}

#[derive(Serialize,Deserialize)]
pub struct SigninOutput{
    pub token:String,
    pub message:String
}

#[derive(Serialize,Deserialize)]
pub struct AddRegionOutput{
    pub id:String,
    pub message:String
}

#[derive(Serialize,Deserialize)]
pub struct AddTickOutput{
    pub id:String,
    pub message:String
}

