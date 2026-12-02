use alloc::string::String;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Provenance {
    source_identity: String,
    source_revision: String,
    derivation: String,
}

impl Provenance {
    pub fn new(source_identity: String, source_revision: String, derivation: String) -> Self {
        Self {
            source_identity,
            source_revision,
            derivation,
        }
    }

    pub fn source_identity(&self) -> &str {
        &self.source_identity
    }

    pub fn source_revision(&self) -> &str {
        &self.source_revision
    }

    pub fn derivation(&self) -> &str {
        &self.derivation
    }

    pub fn into_parts(self) -> (String, String, String) {
        (self.source_identity, self.source_revision, self.derivation)
    }
}
