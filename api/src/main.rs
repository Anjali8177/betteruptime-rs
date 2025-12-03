
use poem::EndpointExt;
use poem::http::{StatusCode, response};
use poem::{get, post, handler, listener::TcpListener, web::Path, Route, Server};
use poem::web::Json;
use crate::config::Config;
use crate::request_input::{CreateWebsiteInput, Region, SigninInput, SignupInput, WebsiteTick};
use crate::request_ouput::{AddRegionOutput, AddTickOutput, CreateWebsiteOutput, SigninOutput, SignupOutput};
use store::Store;
use poem::web::Data;

pub mod request_input;
pub mod request_ouput;
pub mod config;

#[handler]
fn getStatus(Path(websiteId): Path<String>) -> String {
    format!("hello: {}", websiteId)
}

#[handler]
async fn create_website(store:Data<&Store>,Json(data):Json<CreateWebsiteInput>)-> Json<CreateWebsiteOutput> {
    
    let website=store
    .create_website(&data.user_id, &data.url)
    .await
    .unwrap();
    
    let response =CreateWebsiteOutput{
        id:website.id
    } ;
    Json(response)
}
#[handler]
async fn signup(store: Data<&Store>,Json(data):Json<SignupInput>)->Json<SignupOutput>{
    let id=String::from("1234");

    
        let user = store
        .create_user(&data.name, &data.email,&data.password)
        .await
        .unwrap();
    let resp= SignupOutput{
        user_id:user.id,
        message:String::from("Signed up successfully")
    };

    Json(resp)
}
#[handler]
async fn signin(store:Data<&Store>,Json(data):Json<SigninInput>)->Json<SigninOutput>{
    let user=store
    .find_user(&data.email, &data.password)
    .await
    .unwrap();
   
      let response=SigninOutput{
        token:user.id,
        message:String::from("hello")
      };
   
     Json(response)
   

    
}
#[handler]
async fn add_region(store:Data<&Store>,Json(data):Json<Region>)->Json<AddRegionOutput>{
let region=store.add_region(&data.name).await.unwrap();

let response=AddRegionOutput{
    id:region.id,
    message:String::from("Region added successfully..")
};
Json(response)

}


#[handler]
async fn add_status(store:Data<&Store>,Json(data):Json<WebsiteTick>,Path((region_id,website_id)): Path<(String,String)>)->Json<AddTickOutput>{
     format!("hello: {}", region_id);
  let status=store.create_website_tick(&website_id,&region_id,&data.status,data.responseTime).await.unwrap();


let response=AddTickOutput{
    id:status.id,
    message:String::from("Status of website with id added successfully..")
};
Json(response)

}


#[tokio::main]

async fn main() -> Result<(), std::io::Error> {
    let config=Config::default();
    let db = Store::new(&config.db_url)
        .await
        .expect("DB connect failed");
    
    let app = Route::new().at("/status/:websiteId", get(getStatus))
    .at("/signup", post(signup))
    .at("/signin",post(signin))
    .at("/add-website",post(create_website))
    .at("/api/v1/add-region",post(add_region))
    .at("/api/v1/add-status/:region_id/:website_id",post(add_status))
    .data(db);
    

    Server::new(TcpListener::bind("0.0.0.0:3000"))
      .run(app)
      .await
}