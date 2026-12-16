//! Agregado `Entity`. Las invariantes viven aquí (RA-001): el controller nunca decide.

use ncp_core::{
    error::ErrorCode,
    ids::EntityId,
    trust::{SignatureProfile, TrustLevel},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityStatus {
    Submitted,
    Verified,
    Listed,
    Suspended,
    Expired,
    Withdrawn,
}

impl EntityStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Submitted => "submitted",
            Self::Verified => "verified",
            Self::Listed => "listed",
            Self::Suspended => "suspended",
            Self::Expired => "expired",
            Self::Withdrawn => "withdrawn",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "submitted" => Self::Submitted,
            "verified" => Self::Verified,
            "listed" => Self::Listed,
            "suspended" => Self::Suspended,
            "expired" => Self::Expired,
            "withdrawn" => Self::Withdrawn,
            _ => return None,
        })
    }

    /// Transiciones permitidas (Anexo B.5). Coincide con `registry.expire_stale()` en SQL.
    pub fn can_transition_to(self, next: Self) -> bool {
        use EntityStatus::*;
        matches!(
            (self, next),
            (Submitted, Verified)
                | (Submitted, Withdrawn)
                | (Verified, Listed)
                | (Verified, Suspended)
                | (Verified, Withdrawn)
                | (Verified, Expired)
                | (Listed, Expired)
                | (Listed, Suspended)
                | (Listed, Withdrawn)
                | (Suspended, Verified)
                | (Suspended, Withdrawn)
                | (Expired, Listed)
                | (Expired, Withdrawn)
        )
    }

    /// Solo `listed` aparece en búsqueda y resolución.
    pub fn is_discoverable(self) -> bool {
        self == Self::Listed
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum EntityError {
    EmptyName,
    NameTooLong,
    InvalidDomain,
    InvalidTransition {
        from: EntityStatus,
        to: EntityStatus,
    },
    TrustBelowMinimum {
        required: TrustLevel,
        got: TrustLevel,
    },
}

#[derive(Clone, Debug)]
pub struct Entity {
    id: EntityId,
    name: String,
    status: EntityStatus,
    trust_level: TrustLevel,
    home_domain: Option<String>,
    pq_required: bool,
    pq_required_since: Option<i64>,
}

impl Entity {
    pub fn register(id: EntityId, name: &str) -> Result<Self, EntityError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(EntityError::EmptyName);
        }
        if name.chars().count() > 200 {
            return Err(EntityError::NameTooLong);
        }
        Ok(Self {
            id,
            name: name.to_owned(),
            status: EntityStatus::Submitted,
            trust_level: TrustLevel::T0,
            home_domain: None,
            pq_required: false,
            pq_required_since: None,
        })
    }

    pub fn id(&self) -> &EntityId {
        &self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn status(&self) -> EntityStatus {
        self.status
    }
    pub fn trust_level(&self) -> TrustLevel {
        self.trust_level
    }
    pub fn home_domain(&self) -> Option<&str> {
        self.home_domain.as_deref()
    }
    pub fn pq_required(&self) -> bool {
        self.pq_required
    }

    fn transition(&mut self, next: EntityStatus) -> Result<(), EntityError> {
        if !self.status.can_transition_to(next) {
            return Err(EntityError::InvalidTransition {
                from: self.status,
                to: next,
            });
        }
        self.status = next;
        Ok(())
    }

    /// Firma y política del manifiesto verificadas; fija el nivel de confianza alcanzado.
    pub fn mark_verified(&mut self, level: TrustLevel) -> Result<(), EntityError> {
        self.transition(EntityStatus::Verified)?;
        self.trust_level = level;
        Ok(())
    }

    /// `verified`/`expired` → `listed`, solo si el nivel alcanza el mínimo de la instancia.
    pub fn list(&mut self, min_trust: TrustLevel) -> Result<(), EntityError> {
        if self.trust_level < min_trust {
            return Err(EntityError::TrustBelowMinimum {
                required: min_trust,
                got: self.trust_level,
            });
        }
        self.transition(EntityStatus::Listed)
    }

    pub fn expire(&mut self) -> Result<(), EntityError> {
        self.transition(EntityStatus::Expired)
    }
    pub fn suspend(&mut self) -> Result<(), EntityError> {
        self.transition(EntityStatus::Suspended)
    }
    pub fn withdraw(&mut self) -> Result<(), EntityError> {
        self.transition(EntityStatus::Withdrawn)
    }

    /// Dominio verificado (desafío superado): sube la confianza al menos a T1.
    pub fn bind_domain(&mut self, domain: &str) -> Result<(), EntityError> {
        if !is_valid_domain(domain) {
            return Err(EntityError::InvalidDomain);
        }
        self.home_domain = Some(domain.to_owned());
        if self.trust_level < TrustLevel::T1 {
            self.trust_level = TrustLevel::T1;
        }
        Ok(())
    }

    /// Estado *sticky* (Anexo A.11): una vez visto un manifiesto PQC, no se acepta uno más débil.
    /// Idempotente: conserva la fecha original.
    pub fn require_pq(&mut self, now: i64) {
        if !self.pq_required {
            self.pq_required = true;
            self.pq_required_since = Some(now);
        }
    }

    pub fn check_profile_allowed(&self, profile: SignatureProfile) -> Result<(), ErrorCode> {
        if self.pq_required && profile.min_pq() == 0 {
            Err(ErrorCode::SigDowngrade)
        } else {
            Ok(())
        }
    }
}

/// Dominio en minúsculas, etiquetas `[a-z0-9-]`, al menos un punto y TLD alfabético ≥ 2.
pub fn is_valid_domain(d: &str) -> bool {
    if d.is_empty() || d.len() > 253 {
        return false;
    }
    let labels: Vec<&str> = d.split('.').collect();
    if labels.len() < 2 {
        return false;
    }
    let label_ok = |l: &str| {
        !l.is_empty()
            && l.len() <= 63
            && !l.starts_with('-')
            && !l.ends_with('-')
            && l.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    let tld = labels[labels.len() - 1];
    labels.iter().all(|l| label_ok(l))
        && tld.len() >= 2
        && tld.bytes().all(|b| b.is_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entity() -> Entity {
        Entity::register(
            EntityId::parse("ncp:entity:co:business:hotel-caribe").unwrap(),
            "Hotel Caribe",
        )
        .unwrap()
    }

    #[test]
    fn name_rules() {
        let id = EntityId::parse("ncp:entity:co:business:hotel-caribe").unwrap();
        assert_eq!(
            Entity::register(id.clone(), "   ").unwrap_err(),
            EntityError::EmptyName
        );
        assert_eq!(
            Entity::register(id, &"x".repeat(201)).unwrap_err(),
            EntityError::NameTooLong
        );
    }

    #[test]
    fn happy_path_to_listed() {
        let mut e = entity();
        assert_eq!(e.status(), EntityStatus::Submitted);
        e.mark_verified(TrustLevel::T1).unwrap();
        e.list(TrustLevel::T1).unwrap();
        assert!(e.status().is_discoverable());
    }

    #[test]
    fn cannot_list_below_minimum_trust() {
        let mut e = entity();
        e.mark_verified(TrustLevel::T0).unwrap();
        assert_eq!(
            e.list(TrustLevel::T1),
            Err(EntityError::TrustBelowMinimum {
                required: TrustLevel::T1,
                got: TrustLevel::T0
            })
        );
        assert_eq!(e.status(), EntityStatus::Verified);
    }

    #[test]
    fn invalid_transitions() {
        let mut e = entity();
        assert!(
            matches!(
                e.list(TrustLevel::T0),
                Err(EntityError::InvalidTransition { .. })
            ),
            "submitted no pasa directo a listed"
        );
        e.withdraw().unwrap();
        assert!(e.suspend().is_err(), "withdrawn es terminal");
        for next in [
            EntityStatus::Submitted,
            EntityStatus::Verified,
            EntityStatus::Listed,
        ] {
            assert!(!EntityStatus::Withdrawn.can_transition_to(next));
        }
    }

    #[test]
    fn expired_can_be_renewed() {
        let mut e = entity();
        e.mark_verified(TrustLevel::T1).unwrap();
        e.list(TrustLevel::T0).unwrap();
        e.expire().unwrap();
        assert!(!e.status().is_discoverable());
        e.list(TrustLevel::T0).unwrap();
        assert!(e.status().is_discoverable());
    }

    #[test]
    fn domain_binding_raises_trust() {
        let mut e = entity();
        assert_eq!(e.trust_level(), TrustLevel::T0);
        e.bind_domain("hotelcaribe.example").unwrap();
        assert_eq!(e.trust_level(), TrustLevel::T1);
        assert_eq!(
            e.bind_domain("Hotel.Example"),
            Err(EntityError::InvalidDomain)
        );
        assert_eq!(e.bind_domain("localhost"), Err(EntityError::InvalidDomain));
    }

    #[test]
    fn sticky_pq_blocks_downgrade() {
        let mut e = entity();
        assert!(e.check_profile_allowed(SignatureProfile::SigC1).is_ok());
        e.require_pq(100);
        e.require_pq(200);
        assert_eq!(e.pq_required_since, Some(100), "idempotente");
        assert_eq!(
            e.check_profile_allowed(SignatureProfile::SigC1),
            Err(ErrorCode::SigDowngrade)
        );
        assert!(e.check_profile_allowed(SignatureProfile::SigH1).is_ok());
    }

    #[test]
    fn status_strings_roundtrip() {
        for s in [
            EntityStatus::Submitted,
            EntityStatus::Verified,
            EntityStatus::Listed,
            EntityStatus::Suspended,
            EntityStatus::Expired,
            EntityStatus::Withdrawn,
        ] {
            assert_eq!(EntityStatus::parse(s.as_str()), Some(s));
        }
    }
}
