use actix_web::{App, HttpServer, Responder, get};
use tracing_actix_web::TracingLogger;


#[get("/")]
#[tracing::instrument]
async fn index() -> impl Responder {
    tracing::info!("index called");
    "ok"
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let log_filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
    let log_subscriber = tracing_subscriber::fmt().with_env_filter(log_filter).json();
    log_subscriber.init();

    let server = HttpServer::new(|| {
        App::new()
            .wrap(TracingLogger::default())
            .service(index)
    })
        .bind(("0.0.0.0", 8000))?
    .run();

    server.await
}
