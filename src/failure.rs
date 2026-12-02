use alloc::{string::String, vec::Vec};
use core::fmt;

use crate::Provenance;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GraphFailure {
    failing_operation: String,
    operand_provenance: Provenance,
    violated_condition: String,
    witness: Option<String>,
    contributing_failures: Vec<GraphFailure>,
}

impl GraphFailure {
    pub fn new(
        failing_operation: String,
        operand_provenance: Provenance,
        violated_condition: String,
        witness: Option<String>,
        contributing_failures: Vec<GraphFailure>,
    ) -> Self {
        Self {
            failing_operation,
            operand_provenance,
            violated_condition,
            witness,
            contributing_failures,
        }
    }

    pub fn failing_operation(&self) -> &str {
        &self.failing_operation
    }

    pub fn operand_provenance(&self) -> &Provenance {
        &self.operand_provenance
    }

    pub fn violated_condition(&self) -> &str {
        &self.violated_condition
    }

    pub fn witness(&self) -> Option<&str> {
        self.witness.as_deref()
    }

    pub fn contributing_failures(&self) -> &[GraphFailure] {
        &self.contributing_failures
    }

    pub fn into_parts(
        self,
    ) -> (
        String,
        Provenance,
        String,
        Option<String>,
        Vec<GraphFailure>,
    ) {
        (
            self.failing_operation,
            self.operand_provenance,
            self.violated_condition,
            self.witness,
            self.contributing_failures,
        )
    }
}

impl fmt::Display for GraphFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}: {}",
            self.failing_operation, self.violated_condition
        )
    }
}

#[cfg(feature = "std")]
impl std::error::Error for GraphFailure {}

pub(crate) fn mismatch_witness(expected: &str, actual: &str) -> String {
    alloc::format!(
        "expected:{}:{expected};actual:{}:{actual}",
        expected.len(),
        actual.len()
    )
}
