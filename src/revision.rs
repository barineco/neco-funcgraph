use alloc::string::String;

use crate::{
    ApplicationIdentity, FunctionIdentity, LearningAttemptIdentity, ObservationProfileIdentity,
    ParameterBindingIdentity, ParameterIdentity, ProductIdentity, RequirementIdentity,
    RewriteIdentity,
};

macro_rules! revision {
    ($name:ident) => {
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: String) -> Self {
                Self(value)
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }

            pub fn into_string(self) -> String {
                self.0
            }
        }
    };
}

revision!(GraphRevision);
revision!(ParameterStoreRevision);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LearningStateRevision {
    graph_revision: GraphRevision,
    parameter_store_revision: ParameterStoreRevision,
}

impl LearningStateRevision {
    pub fn new(
        graph_revision: GraphRevision,
        parameter_store_revision: ParameterStoreRevision,
    ) -> Self {
        Self {
            graph_revision,
            parameter_store_revision,
        }
    }

    pub fn graph_revision(&self) -> &GraphRevision {
        &self.graph_revision
    }

    pub fn parameter_store_revision(&self) -> &ParameterStoreRevision {
        &self.parameter_store_revision
    }

    pub fn into_parts(self) -> (GraphRevision, ParameterStoreRevision) {
        (self.graph_revision, self.parameter_store_revision)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QualifiedRevision<I, R> {
    identity: I,
    revision: R,
}

impl<I, R> QualifiedRevision<I, R> {
    pub fn identity(&self) -> &I {
        &self.identity
    }

    pub fn revision(&self) -> &R {
        &self.revision
    }

    pub fn into_parts(self) -> (I, R) {
        (self.identity, self.revision)
    }

    pub(crate) fn from_parts(identity: I, revision: R) -> Self {
        Self { identity, revision }
    }
}

macro_rules! qualified_revision_constructor {
    ($identity:ty, $revision:ty) => {
        impl QualifiedRevision<$identity, $revision> {
            pub fn new(identity: $identity, revision: $revision) -> Self {
                Self { identity, revision }
            }
        }
    };
}

macro_rules! qualified_revision_constructors {
    ($identity:ty) => {
        qualified_revision_constructor!($identity, GraphRevision);
        qualified_revision_constructor!($identity, ParameterStoreRevision);
    };
}

qualified_revision_constructors!(FunctionIdentity);
qualified_revision_constructors!(ApplicationIdentity);
qualified_revision_constructors!(ProductIdentity);
qualified_revision_constructors!(RequirementIdentity);
qualified_revision_constructors!(ParameterIdentity);
qualified_revision_constructors!(ParameterBindingIdentity);
qualified_revision_constructors!(RewriteIdentity);
qualified_revision_constructors!(LearningAttemptIdentity);
qualified_revision_constructors!(ObservationProfileIdentity);
