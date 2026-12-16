//! Política por par seguido (Anexo B.8, paso 5).

use ncp_core::trust::{SignatureProfile, TrustLevel};

#[derive(Clone, Debug)]
pub struct PeerPolicy {
    pub trust_floor: TrustLevel,
    /// `None` = acepta cualquier perfil admitido por la instancia.
    pub accepted_profiles: Option<Vec<SignatureProfile>>,
}

impl PeerPolicy {
    /// ¿Se admite una referencia importada con este nivel (verificado localmente) y perfil?
    pub fn admits(&self, level: TrustLevel, profile: SignatureProfile) -> bool {
        let profile_ok = match &self.accepted_profiles {
            None => true,
            Some(list) => list.contains(&profile),
        };
        level >= self.trust_floor && profile_ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floor_and_profiles() {
        let p = PeerPolicy {
            trust_floor: TrustLevel::T1,
            accepted_profiles: Some(vec![SignatureProfile::SigH1]),
        };
        assert!(p.admits(TrustLevel::T2, SignatureProfile::SigH1));
        assert!(!p.admits(TrustLevel::T0, SignatureProfile::SigH1));
        assert!(!p.admits(TrustLevel::T2, SignatureProfile::SigC1));
        let open = PeerPolicy {
            trust_floor: TrustLevel::T0,
            accepted_profiles: None,
        };
        assert!(open.admits(TrustLevel::T0, SignatureProfile::SigC1));
    }
}
