//! Módulo `manifests`. Manifiestos firmados: publicación idempotente por digest, anti-rollback, expiración y atestaciones (B.7).
//!
//! Las cuatro capas siguen RDD-SPEC §5: `presentation` → `application` → `domain`, y
//! `infrastructure` implementa los puertos de `domain`. Este módulo NO importa archivos internos
//! de otro módulo (RA-004); lo compartido vive en los crates `ncp-*`.
//!
//! La raíz de composición (`pub fn module() -> Module` y las impls de DI) la añade
//! `rdd g module manifests` cuando se generen `infrastructure` y `presentation`.

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;
