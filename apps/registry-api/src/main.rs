//! registry-api — NEXORA Registry (NCP-0004), construido con `rdd`.
//!
//! Raíz de composición. Cada módulo (`entities`, `manifests`, `keysets`, `federation`) sigue las
//! cuatro capas de rdd. `domain/` y `application/` ya contienen la lógica; `infrastructure/` y
//! `presentation/` se generan con `rdd g module` (ver README del directorio) y después se
//! registran aquí con `.module(modules::<m>::module())`.
#![allow(dead_code)] // hasta cablear los módulos

mod config;
mod generated;
mod modules;

use rdd::prelude::*;

#[rdd::main]
async fn main() -> Result<()> {
    let cfg = config::app_config::AppConfig::from_env();
    App::new()
        // .module(modules::entities::module())
        // .module(modules::manifests::module())
        // .module(modules::keysets::module())
        // .module(modules::federation::module())
        .run(&cfg.addr)
        .await
}
