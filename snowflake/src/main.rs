mod snowflake;

//use std::hint::black_box;
//use std::time::Instant;
use snowflake::Snowflake;
use zookeeper_client::Client;
use axum::{routing::get, Router};
use std::sync::{OnceLock, Mutex};
static GENERATOR: OnceLock<Mutex<Snowflake>> = OnceLock::new(); //allow one generator per instance
async fn hello() -> &'static str {
    "Hello World"
}
async fn health() -> String {
    let generator = GENERATOR.get().unwrap().lock().unwrap();
    generator.debug_info()
}

async fn id() -> String {
    let mut generator = GENERATOR.get().unwrap().lock().unwrap();

    let id = generator.snowflake().unwrap();

    id.to_string()
    //println!("ID: {}", id);
    //println!("Binary ID:  {:064b}", id);

  //  black_box(id);
}



#[tokio::main]
async fn main() {
    let client = Client::connect("zookeeper:2181")
        .await
        .unwrap();
    let generator = Snowflake::new(client)
        .await
        .unwrap();
    // store the gen
    assert!(GENERATOR.set(Mutex::new(generator)).is_ok());


    let app = Router::new()
        .route("/", get(hello))
        .route("/id", get(id))
        .route("/health", get(health));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8081")
        .await
        .unwrap();

    println!("Server listening on port 8081");
    axum::serve(listener, app).await.unwrap();
}

