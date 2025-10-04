use actix_cors::Cors;
use actix_web::{App, HttpResponse, HttpServer, http, web};

mod adapter;
mod api;
mod domain;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        let cors = Cors::default()
            .allowed_origin("http://localhost:5173")
            .allowed_origin("http://127.0.0.1:5173")
            .allowed_methods(vec!["GET", "POST", "OPTIONS"])
            .allowed_headers(vec![http::header::CONTENT_TYPE, http::header::ACCEPT])
            .max_age(3600);

        App::new().wrap(cors).service(api::handler::scan)
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
