//! Controller principal de la demo NCP con Rukito (rdd).
//!
//! Ejemplo didáctico: expone el manifest y endpoints simples para
//! perfiles PAYABLE (catálogo) y BOOKABLE (servicios/reserva).

use rdd::controller;
use rdd::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

// Fuente canónica NCP (RFC-0003): /.well-known/ncp/manifest.json
const MANIFEST_JSON: &str = include_str!("../public/.well-known/ncp/manifest.json");

fn manifest() -> Value {
    serde_json::from_str(MANIFEST_JSON).expect("manifest.json válido")
}

fn offerings_by_type(kind: &str) -> Vec<Value> {
    manifest()["offerings"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|o| o.get("type").and_then(Value::as_str) == Some(kind))
        .collect()
}

#[derive(Deserialize)]
pub struct HoldRequest {
    pub offering_id: Option<String>,
    pub requested_slot: Option<String>,
}

#[derive(Serialize)]
pub struct HoldResponse {
    pub hold_id: String,
    pub status: String,
    pub offering_id: String,
    pub offering_name: String,
    pub requested_slot: String,
    pub expires_in_minutes: i32,
    pub note: String,
}

pub struct AppController;

#[controller("/")]
impl AppController {
    /// Índice simple para humanos.
    #[get("/")]
    async fn index() -> Result<Value> {
        let m = manifest();
        Ok(serde_json::json!({
            "name": m["identity"]["name"],
            "profiles": m["profiles"],
            "framework": "rukito/rdd",
            "endpoints": {
                "manifest": "GET /.well-known/ncp/manifest.json",
                "manifest_alias": "GET /manifest",
                "catalog": "GET /catalog",
                "services": "GET /services",
                "booking_hold": "POST /booking/hold"
            }
        }))
    }

    /// Descubrimiento NCP: manifest público (ruta estándar RFC-0003).
    #[get("/.well-known/ncp/manifest.json")]
    async fn manifest_well_known() -> Result<Value> {
        Ok(manifest())
    }

    /// Alias didáctico.
    #[get("/manifest")]
    async fn manifest_endpoint() -> Result<Value> {
        Ok(manifest())
    }

    /// PAYABLE: productos de belleza.
    #[get("/catalog")]
    async fn catalog() -> Result<Value> {
        Ok(serde_json::json!({ "profile": "PAYABLE", "items": offerings_by_type("product") }))
    }

    /// BOOKABLE: servicios de SPA.
    #[get("/services")]
    async fn services() -> Result<Value> {
        Ok(serde_json::json!({ "profile": "BOOKABLE", "items": offerings_by_type("service") }))
    }

    /// BOOKABLE: retención de cita (demo didáctica, no persistente).
    #[post("/booking/hold", status = 201)]
    async fn booking_hold(body: Json<HoldRequest>) -> Result<HoldResponse> {
        let body = body.into_inner();
        let services = offerings_by_type("service");
        let offering = body
            .offering_id
            .as_ref()
            .and_then(|id| services.iter().find(|s| s.get("id").and_then(Value::as_str) == Some(id)))
            .cloned()
            .or_else(|| services.first().cloned())
            .unwrap_or_else(|| serde_json::json!({"id":"unknown","name":"unknown"}));

        Ok(HoldResponse {
            hold_id: format!("hold_demo_{}", uuid::Uuid::new_v4()),
            status: "held".to_string(),
            offering_id: offering.get("id").and_then(Value::as_str).unwrap_or_default().to_string(),
            offering_name: offering.get("name").and_then(Value::as_str).unwrap_or_default().to_string(),
            requested_slot: body.requested_slot.unwrap_or_else(|| "2026-12-20T15:00:00-05:00".to_string()),
            expires_in_minutes: 15,
            note: "Demo didáctica con Rukito/rdd: la retención no se persiste.".to_string(),
        })
    }
}
