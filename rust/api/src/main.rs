
use axum::routing::post;
use axum::{
    routing::get,
    Router,
};
mod routes;
use routes::website::{get_website, create_website};
mod request_input;
mod request_output;
use db;

#[tokio::main]
async fn main() {
    // build our application with a single route
    let app = Router::new()
        .route("/website/{website}", get( get_website))
        .route("/website", post(create_website));
        

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();
    println!("server is running on port 8000");
    axum::serve(listener, app).await.unwrap();
}



