//! Identificadores NCP.
//!
//! - Entidad: `ncp:entity:<jur>:<tipo>:<slug>` (Anexo B.4).
//! - Clave:   `ncp:key:sha256:<43 caracteres base64url>` (Anexo A.8.1).

use core::fmt;
use core::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EntityType {
    Business,
    Individual,
    Organization,
}

impl EntityType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Business => "business",
            Self::Individual => "individual",
            Self::Organization => "organization",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "business" => Some(Self::Business),
            "individual" => Some(Self::Individual),
            "organization" => Some(Self::Organization),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdError {
    Prefix,
    Parts,
    Jurisdiction,
    EntityType,
    SlugLength,
    SlugFormat,
    KeyFormat,
}

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Prefix => "el identificador debe empezar por `ncp:entity:`",
            Self::Parts => "se esperaban 5 partes separadas por `:`",
            Self::Jurisdiction => "la jurisdicción debe ser ISO 3166-1 alfa-2 en minúsculas",
            Self::EntityType => "tipo de entidad desconocido",
            Self::SlugLength => "el slug debe tener entre 3 y 63 caracteres",
            Self::SlugFormat => "el slug admite [a-z0-9] separados por guiones simples",
            Self::KeyFormat => "formato de kid inválido",
        })
    }
}

impl std::error::Error for IdError {}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EntityId {
    raw: String,
    entity_type: EntityType,
}

impl EntityId {
    pub fn parse(s: &str) -> Result<Self, IdError> {
        if !s.starts_with("ncp:entity:") {
            return Err(IdError::Prefix);
        }
        let parts: Vec<&str> = s.split(':').collect();
        if parts.len() != 5 {
            return Err(IdError::Parts);
        }
        let jur = parts[2];
        if jur.len() != 2 || !jur.bytes().all(|b| b.is_ascii_lowercase()) {
            return Err(IdError::Jurisdiction);
        }
        let entity_type = EntityType::parse(parts[3]).ok_or(IdError::EntityType)?;
        let slug = parts[4];
        if !(3..=63).contains(&slug.len()) {
            return Err(IdError::SlugLength);
        }
        let ok = slug.split('-').all(|seg| {
            !seg.is_empty()
                && seg
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        });
        if !ok {
            return Err(IdError::SlugFormat);
        }
        Ok(Self {
            raw: s.to_owned(),
            entity_type,
        })
    }

    pub fn as_str(&self) -> &str {
        &self.raw
    }

    /// Jurisdicción en minúsculas (`co`).
    pub fn jurisdiction(&self) -> &str {
        self.raw.split(':').nth(2).unwrap_or_default()
    }

    pub fn entity_type(&self) -> EntityType {
        self.entity_type
    }

    pub fn slug(&self) -> &str {
        self.raw.split(':').nth(4).unwrap_or_default()
    }
}

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.raw)
    }
}

impl FromStr for EntityId {
    type Err = IdError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct KeyId(String);

impl KeyId {
    const PREFIX: &'static str = "ncp:key:sha256:";

    pub fn parse(s: &str) -> Result<Self, IdError> {
        let rest = s.strip_prefix(Self::PREFIX).ok_or(IdError::KeyFormat)?;
        let ok = rest.len() == 43
            && rest
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if ok {
            Ok(Self(s.to_owned()))
        } else {
            Err(IdError::KeyFormat)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_spec_example() {
        let id = EntityId::parse("ncp:entity:co:business:hotel-caribe").unwrap();
        assert_eq!(id.jurisdiction(), "co");
        assert_eq!(id.entity_type(), EntityType::Business);
        assert_eq!(id.slug(), "hotel-caribe");
    }

    #[test]
    fn rejects_malformed_ids() {
        use IdError::*;
        let cases = [
            ("urn:entity:co:business:abc", Prefix),
            ("ncp:entity:co:business", Parts),
            ("ncp:entity:COL:business:hotel", Jurisdiction),
            ("ncp:entity:co:shop:hotel", EntityType),
            ("ncp:entity:co:business:ab", SlugLength),
            ("ncp:entity:co:business:Hotel", SlugFormat),
            ("ncp:entity:co:business:hotel--x", SlugFormat),
            ("ncp:entity:co:business:-hotel", SlugFormat),
        ];
        for (input, want) in cases {
            assert_eq!(EntityId::parse(input), Err(want.clone()), "{input}");
        }
    }

    #[test]
    fn key_ids() {
        let ok = format!("ncp:key:sha256:{}", "A".repeat(43));
        assert!(KeyId::parse(&ok).is_ok());
        assert!(KeyId::parse(&format!("ncp:key:sha256:{}", "A".repeat(42))).is_err());
        assert!(KeyId::parse("ncp:key:sha1:xxxx").is_err());
    }
}
