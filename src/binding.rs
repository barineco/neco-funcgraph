use core::fmt;

use crate::{
    ApplicationIdentity, FunctionIdentity, GraphFailure, GraphRevision, ParameterBindingIdentity,
    ParameterIdentity, ParameterStoreRevision,
};

#[derive(Clone, Debug, Eq, PartialEq)]
enum BindingMode {
    Shared {
        owner_function_identity: FunctionIdentity,
    },
    Cloned {
        owner_application_identity: ApplicationIdentity,
        clone_origin_binding_identity: ParameterBindingIdentity,
        clone_origin_revision: ParameterStoreRevision,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParameterBinding {
    identity: ParameterBindingIdentity,
    parameter_identity: ParameterIdentity,
    value_revision: ParameterStoreRevision,
    mode: BindingMode,
}

impl ParameterBinding {
    pub fn shared(
        identity: ParameterBindingIdentity,
        owner_function_identity: FunctionIdentity,
        parameter_identity: ParameterIdentity,
        value_revision: ParameterStoreRevision,
    ) -> Self {
        Self {
            identity,
            parameter_identity,
            value_revision,
            mode: BindingMode::Shared {
                owner_function_identity,
            },
        }
    }

    pub fn cloned(
        identity: ParameterBindingIdentity,
        owner_application_identity: ApplicationIdentity,
        parameter_identity: ParameterIdentity,
        value_revision: ParameterStoreRevision,
        clone_origin_binding_identity: ParameterBindingIdentity,
        clone_origin_revision: ParameterStoreRevision,
    ) -> Self {
        Self {
            identity,
            parameter_identity,
            value_revision,
            mode: BindingMode::Cloned {
                owner_application_identity,
                clone_origin_binding_identity,
                clone_origin_revision,
            },
        }
    }

    pub fn identity(&self) -> &ParameterBindingIdentity {
        &self.identity
    }

    pub fn parameter_identity(&self) -> &ParameterIdentity {
        &self.parameter_identity
    }

    pub fn value_revision(&self) -> &ParameterStoreRevision {
        &self.value_revision
    }

    pub fn is_shared(&self) -> bool {
        matches!(self.mode, BindingMode::Shared { .. })
    }

    pub fn is_cloned(&self) -> bool {
        matches!(self.mode, BindingMode::Cloned { .. })
    }

    pub fn owner_function_identity(&self) -> Option<&FunctionIdentity> {
        match &self.mode {
            BindingMode::Shared {
                owner_function_identity,
            } => Some(owner_function_identity),
            BindingMode::Cloned { .. } => None,
        }
    }

    pub fn owner_application_identity(&self) -> Option<&ApplicationIdentity> {
        match &self.mode {
            BindingMode::Shared { .. } => None,
            BindingMode::Cloned {
                owner_application_identity,
                ..
            } => Some(owner_application_identity),
        }
    }

    pub fn clone_origin_binding_identity(&self) -> Option<&ParameterBindingIdentity> {
        match &self.mode {
            BindingMode::Shared { .. } => None,
            BindingMode::Cloned {
                clone_origin_binding_identity,
                ..
            } => Some(clone_origin_binding_identity),
        }
    }

    pub fn clone_origin_revision(&self) -> Option<&ParameterStoreRevision> {
        match &self.mode {
            BindingMode::Shared { .. } => None,
            BindingMode::Cloned {
                clone_origin_revision,
                ..
            } => Some(clone_origin_revision),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParameterBindingDeclaration {
    source_graph_revision: GraphRevision,
    result_graph_revision: GraphRevision,
    binding: ParameterBinding,
}

impl ParameterBindingDeclaration {
    pub fn new(
        source_graph_revision: GraphRevision,
        result_graph_revision: GraphRevision,
        binding: ParameterBinding,
    ) -> Self {
        Self {
            source_graph_revision,
            result_graph_revision,
            binding,
        }
    }

    pub fn source_graph_revision(&self) -> &GraphRevision {
        &self.source_graph_revision
    }

    pub fn result_graph_revision(&self) -> &GraphRevision {
        &self.result_graph_revision
    }

    pub fn binding(&self) -> &ParameterBinding {
        &self.binding
    }

    pub fn into_parts(self) -> (GraphRevision, GraphRevision, ParameterBinding) {
        (
            self.source_graph_revision,
            self.result_graph_revision,
            self.binding,
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParameterBindingFailure {
    graph_failure: GraphFailure,
}

impl ParameterBindingFailure {
    pub fn new(graph_failure: GraphFailure) -> Self {
        Self { graph_failure }
    }

    pub fn graph_failure(&self) -> &GraphFailure {
        &self.graph_failure
    }

    pub fn into_graph_failure(self) -> GraphFailure {
        self.graph_failure
    }
}

impl fmt::Display for ParameterBindingFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.graph_failure.fmt(formatter)
    }
}

#[cfg(feature = "std")]
impl std::error::Error for ParameterBindingFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.graph_failure)
    }
}
