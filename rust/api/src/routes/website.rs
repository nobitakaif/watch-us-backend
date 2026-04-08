


use axum::Json;
use db::store::Store;

use crate::request_input::CreateWebsiteInput;
use crate::request_output::CreateWebsiteReponse;


pub async fn get_website() -> String{
    format!("laright")
}

pub async fn create_website(Json(data) : Json<CreateWebsiteInput>) -> Json<CreateWebsiteReponse>{
    print!("{}", data.url);
    // database query
    let store = Store{
        conn : data.url
    };
    Json(CreateWebsiteReponse { id: store.create_website() })
    
}
