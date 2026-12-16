//! Demo NCP Beauty Store con Rukito (rdd).
//!
//! Ejemplo didáctico: backend mínimo que expone un manifest NCP
//! y endpoints PAYABLE/BOOKABLE usando Rukito.

#![allow(dead_code)]

use rdd::prelude::*;

mod app_controller;
mod app_module;
mod app_service;
mod config;
mod generated;
mod modules;

#[rdd::main]
async fn main() -> Result<()> {
    let config = config::app_config::load();
    let addr = format!("{}:{}", config.host, config.port);

    // App mínima: solo el módulo raíz con el controller de demo.
    // Se usa --memory / in_memory para no requerir base de datos.
    let app = App::new()
        .config(config)
        .module(app_module::module());

    let app = if std::env::var("RDD_MEMORY").is_ok() {
        app.in_memory()
    } else {
        app.in_memory() // demo didáctica: sin DB
    };

    app.run(&addr).await
}
