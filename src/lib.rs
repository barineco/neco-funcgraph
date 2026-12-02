#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

extern crate alloc;

mod binding;
mod failure;
mod graph;
#[allow(clippy::result_large_err)]
mod graph_operation;
mod identity;
mod provenance;
mod revision;

pub use binding::{ParameterBinding, ParameterBindingDeclaration, ParameterBindingFailure};
pub use failure::GraphFailure;
pub use graph::{
    Application, ApplicationDeclaration, ApplicationFailure, Connection, FunctionDefinition,
    GraphConstructionFailure, GraphDeclaration, Product, Requirement,
};
pub use graph_operation::{apply_function, bind_parameter, construct_graph};
pub use identity::{
    ApplicationIdentity, FunctionIdentity, LearningAttemptIdentity, ObservationProfileIdentity,
    ParameterBindingIdentity, ParameterIdentity, ProductIdentity, RequirementIdentity,
    RewriteIdentity,
};
pub use provenance::Provenance;
pub use revision::{
    GraphRevision, LearningStateRevision, ParameterStoreRevision, QualifiedRevision,
};

#[doc(hidden)]
#[allow(clippy::result_large_err)]
pub mod __private {
    use crate::{GraphDeclaration, GraphFailure, QualifiedRevision};
    use alloc::string::String;

    pub fn qualified_revision_from_parts<I, R>(
        identity: I,
        revision: R,
    ) -> QualifiedRevision<I, R> {
        QualifiedRevision::from_parts(identity, revision)
    }

    pub fn mismatch_witness(expected: &str, actual: &str) -> String {
        crate::failure::mismatch_witness(expected, actual)
    }

    pub fn validate_partial_graph(
        graph: &GraphDeclaration,
        operation: &str,
    ) -> Result<(), GraphFailure> {
        crate::graph_operation::validate_partial_graph(graph, operation)
    }
}
