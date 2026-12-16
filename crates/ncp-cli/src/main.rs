//! `ncp` — herramienta de línea de comandos de NEXORA/NCP.
//!
//! Hoy: inspección del registro de algoritmos y de los perfiles de firma.
//! Pendiente: `canon`, `sign` y `verify` cuando existan las implementaciones.

use ncp_core::{
    algorithm::{Family, REGISTRY},
    trust::SignatureProfile,
};

fn usage() {
    println!("ncp {} — NEXORA / NCP\n", env!("CARGO_PKG_VERSION"));
    println!("Uso: ncp <comando>\n");
    println!("Comandos:");
    println!("  algs       Registro de algoritmos de firma (Anexo A.6)");
    println!("  profiles   Perfiles de firma SIG-* (Anexo A.7)");
    println!("  help       Esta ayuda");
}

fn algs() {
    println!(
        "{:<20} {:<12} {:<13} {:>8} {:>8}",
        "alg (JOSE)", "familia", "estado", "pk", "firma"
    );
    for i in REGISTRY.iter() {
        let fam = match i.family {
            Family::Classical => "clásico",
            Family::PostQuantum => "post-cuántico",
            Family::Composite => "compuesto",
            Family::NotASignature => "no-firma",
        };
        let n = |v: Option<usize>| v.map_or_else(|| "-".to_string(), |x| x.to_string());
        println!(
            "{:<20} {:<12} {:<13} {:>8} {:>8}",
            i.jose,
            fam,
            format!("{:?}", i.status),
            n(i.public_key_len),
            n(i.signature_len)
        );
    }
}

fn profiles() {
    for p in SignatureProfile::ALL {
        let req: Vec<_> = p.required_algs().iter().map(|a| a.jose_name()).collect();
        let req = if req.is_empty() {
            "un algoritmo compuesto".to_string()
        } else {
            req.join(" + ")
        };
        println!("{:<7} min_pq={}  {}", p.id(), p.min_pq(), req);
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("algs") => algs(),
        Some("profiles") => profiles(),
        Some("help") | Some("--help") | Some("-h") | None => usage(),
        Some(other) => {
            eprintln!("comando desconocido: {other}\n");
            usage();
            std::process::exit(2);
        }
    }
}
