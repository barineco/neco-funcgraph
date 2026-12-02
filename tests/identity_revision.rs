use neco_funcgraph::{
    ApplicationIdentity, FunctionIdentity, GraphFailure, GraphRevision, LearningStateRevision,
    ParameterStoreRevision, Provenance, QualifiedRevision,
};

const OPAQUE_VALUES: [&str; 5] = [" leading ", "", "line\nbreak", "Aa", "e\u{301}"];

macro_rules! string_newtype_roundtrip {
    ($type:ty) => {{
        for value in OPAQUE_VALUES {
            let value = value.to_owned();
            let instance = <$type>::new(value.clone());
            assert_eq!(instance.as_str(), value);
            assert_eq!(instance.into_string(), value);
        }
    }};
}

#[test]
fn identities_and_revisions_preserve_opaque_strings() {
    string_newtype_roundtrip!(FunctionIdentity);
    string_newtype_roundtrip!(ApplicationIdentity);
    string_newtype_roundtrip!(neco_funcgraph::ProductIdentity);
    string_newtype_roundtrip!(neco_funcgraph::RequirementIdentity);
    string_newtype_roundtrip!(neco_funcgraph::ParameterIdentity);
    string_newtype_roundtrip!(neco_funcgraph::ParameterBindingIdentity);
    string_newtype_roundtrip!(neco_funcgraph::RewriteIdentity);
    string_newtype_roundtrip!(neco_funcgraph::LearningAttemptIdentity);
    string_newtype_roundtrip!(neco_funcgraph::ObservationProfileIdentity);
    string_newtype_roundtrip!(GraphRevision);
    string_newtype_roundtrip!(ParameterStoreRevision);
}

#[test]
fn learning_state_keeps_each_revision_independent() {
    let baseline = LearningStateRevision::new(
        GraphRevision::new("graph-a".into()),
        ParameterStoreRevision::new("store-a".into()),
    );
    let graph_changed = LearningStateRevision::new(
        GraphRevision::new("graph-b".into()),
        ParameterStoreRevision::new("store-a".into()),
    );
    let store_changed = LearningStateRevision::new(
        GraphRevision::new("graph-a".into()),
        ParameterStoreRevision::new("store-b".into()),
    );

    assert_ne!(baseline, graph_changed);
    assert_ne!(baseline, store_changed);
    assert_eq!(baseline.graph_revision().as_str(), "graph-a");
    assert_eq!(baseline.parameter_store_revision().as_str(), "store-a");
    assert_eq!(graph_changed.graph_revision().as_str(), "graph-b");
    assert_eq!(graph_changed.parameter_store_revision().as_str(), "store-a");
    assert_eq!(store_changed.graph_revision().as_str(), "graph-a");
    assert_eq!(store_changed.parameter_store_revision().as_str(), "store-b");

    let (graph, store) = graph_changed.into_parts();
    assert_eq!(graph.into_string(), "graph-b");
    assert_eq!(store.into_string(), "store-a");
    let (graph, store) = store_changed.into_parts();
    assert_eq!(graph.into_string(), "graph-a");
    assert_eq!(store.into_string(), "store-b");
}

macro_rules! qualified_matrix {
    ($($identity:ty),+ $(,)?) => {{
        $(
            let graph = QualifiedRevision::<$identity, GraphRevision>::new(
                <$identity>::new("id".into()), GraphRevision::new("graph".into()));
            assert_eq!(graph.identity().as_str(), "id");
            assert_eq!(graph.revision().as_str(), "graph");
            let (id, revision) = graph.into_parts();
            assert_eq!(id.into_string(), "id");
            assert_eq!(revision.into_string(), "graph");
            let store = QualifiedRevision::<$identity, ParameterStoreRevision>::new(
                <$identity>::new("id".into()), ParameterStoreRevision::new("store".into()));
            assert_eq!(store.identity().as_str(), "id");
            assert_eq!(store.revision().as_str(), "store");
        )+
    }};
}

#[test]
fn qualified_revision_constructs_exact_matrix() {
    qualified_matrix!(
        FunctionIdentity,
        ApplicationIdentity,
        neco_funcgraph::ProductIdentity,
        neco_funcgraph::RequirementIdentity,
        neco_funcgraph::ParameterIdentity,
        neco_funcgraph::ParameterBindingIdentity,
        neco_funcgraph::RewriteIdentity,
        neco_funcgraph::LearningAttemptIdentity,
        neco_funcgraph::ObservationProfileIdentity,
    );
}

#[test]
fn provenance_preserves_each_field_for_every_opaque_value() {
    const SOURCE_IDENTITY_SENTINEL: &str = "source-identity-sentinel";
    const SOURCE_REVISION_SENTINEL: &str = "source-revision-sentinel";
    const DERIVATION_SENTINEL: &str = "derivation-sentinel";

    for value in OPAQUE_VALUES {
        let provenance = Provenance::new(
            value.into(),
            SOURCE_REVISION_SENTINEL.into(),
            DERIVATION_SENTINEL.into(),
        );
        assert_eq!(provenance.source_identity(), value);
        assert_eq!(provenance.source_revision(), SOURCE_REVISION_SENTINEL);
        assert_eq!(provenance.derivation(), DERIVATION_SENTINEL);
        assert_eq!(
            provenance.into_parts(),
            (
                value.into(),
                SOURCE_REVISION_SENTINEL.into(),
                DERIVATION_SENTINEL.into()
            )
        );

        let provenance = Provenance::new(
            SOURCE_IDENTITY_SENTINEL.into(),
            value.into(),
            DERIVATION_SENTINEL.into(),
        );
        assert_eq!(provenance.source_identity(), SOURCE_IDENTITY_SENTINEL);
        assert_eq!(provenance.source_revision(), value);
        assert_eq!(provenance.derivation(), DERIVATION_SENTINEL);
        assert_eq!(
            provenance.into_parts(),
            (
                SOURCE_IDENTITY_SENTINEL.into(),
                value.into(),
                DERIVATION_SENTINEL.into()
            )
        );

        let provenance = Provenance::new(
            SOURCE_IDENTITY_SENTINEL.into(),
            SOURCE_REVISION_SENTINEL.into(),
            value.into(),
        );
        assert_eq!(provenance.source_identity(), SOURCE_IDENTITY_SENTINEL);
        assert_eq!(provenance.source_revision(), SOURCE_REVISION_SENTINEL);
        assert_eq!(provenance.derivation(), value);
        assert_eq!(
            provenance.into_parts(),
            (
                SOURCE_IDENTITY_SENTINEL.into(),
                SOURCE_REVISION_SENTINEL.into(),
                value.into()
            )
        );
    }
}

#[test]
fn failure_preserves_payload_and_contributing_failure_order() {
    let provenance = Provenance::new("source".into(), "revision".into(), "derivation".into());
    let grandchild = GraphFailure::new(
        "grandchild".into(),
        Provenance::new(
            "grand-source".into(),
            "grand-revision".into(),
            "grand-derivation".into(),
        ),
        "grand-condition".into(),
        Some("grand-witness".into()),
        vec![],
    );
    let child_one = GraphFailure::new(
        "child-one".into(),
        Provenance::new(
            "child-one-source".into(),
            "child-one-revision".into(),
            "child-one-derivation".into(),
        ),
        "first".into(),
        Some("".into()),
        vec![grandchild],
    );
    let child_two = GraphFailure::new(
        "child-two".into(),
        Provenance::new(
            "child-two-source".into(),
            "child-two-revision".into(),
            "child-two-derivation".into(),
        ),
        "second".into(),
        None,
        vec![],
    );
    let failure = GraphFailure::new(
        "operation".into(),
        provenance.clone(),
        "condition".into(),
        Some("witness".into()),
        vec![child_one, child_two],
    );
    assert_eq!(failure.operand_provenance(), &provenance);
    assert_eq!(
        failure.contributing_failures()[0].failing_operation(),
        "child-one"
    );
    assert_eq!(
        failure.contributing_failures()[1].failing_operation(),
        "child-two"
    );
    assert_eq!(failure.to_string(), "operation: condition");
    let (operation, returned_provenance, condition, witness, children) = failure.into_parts();
    assert_eq!(operation, "operation");
    assert_eq!(returned_provenance, provenance);
    assert_eq!(condition, "condition");
    assert_eq!(witness.as_deref(), Some("witness"));
    assert_eq!(children.len(), 2);
    assert_failure_parts(
        &children[0],
        "child-one",
        (
            "child-one-source",
            "child-one-revision",
            "child-one-derivation",
        ),
        "first",
        Some(""),
        1,
    );
    assert_failure_parts(
        &children[1],
        "child-two",
        (
            "child-two-source",
            "child-two-revision",
            "child-two-derivation",
        ),
        "second",
        None,
        0,
    );
    assert_failure_parts(
        &children[0].contributing_failures()[0],
        "grandchild",
        ("grand-source", "grand-revision", "grand-derivation"),
        "grand-condition",
        Some("grand-witness"),
        0,
    );
}

fn assert_failure_parts(
    failure: &GraphFailure,
    operation: &str,
    provenance: (&str, &str, &str),
    condition: &str,
    witness: Option<&str>,
    contributing_failure_count: usize,
) {
    assert_eq!(failure.failing_operation(), operation);
    assert_eq!(
        (
            failure.operand_provenance().source_identity(),
            failure.operand_provenance().source_revision(),
            failure.operand_provenance().derivation(),
        ),
        provenance
    );
    assert_eq!(failure.violated_condition(), condition);
    assert_eq!(failure.witness(), witness);
    assert_eq!(
        failure.contributing_failures().len(),
        contributing_failure_count
    );
}

#[test]
fn failure_preserves_each_opaque_payload_field_in_accessors_and_parts() {
    const OPERATION_SENTINEL: &str = "operation-sentinel";
    const CONDITION_SENTINEL: &str = "condition-sentinel";
    const WITNESS_SENTINEL: &str = "witness-sentinel";

    for value in OPAQUE_VALUES {
        assert_failure_payload_case(
            value,
            CONDITION_SENTINEL,
            Some(WITNESS_SENTINEL),
            value,
            CONDITION_SENTINEL,
            Some(WITNESS_SENTINEL),
        );
        assert_failure_payload_case(
            OPERATION_SENTINEL,
            value,
            Some(WITNESS_SENTINEL),
            OPERATION_SENTINEL,
            value,
            Some(WITNESS_SENTINEL),
        );
        assert_failure_payload_case(
            OPERATION_SENTINEL,
            CONDITION_SENTINEL,
            Some(value),
            OPERATION_SENTINEL,
            CONDITION_SENTINEL,
            Some(value),
        );
    }
}

fn assert_failure_payload_case(
    operation: &str,
    condition: &str,
    witness: Option<&str>,
    expected_operation: &str,
    expected_condition: &str,
    expected_witness: Option<&str>,
) {
    let provenance = Provenance::new("source".into(), "revision".into(), "derivation".into());
    let failure = GraphFailure::new(
        operation.into(),
        provenance.clone(),
        condition.into(),
        witness.map(str::to_owned),
        vec![],
    );
    assert_eq!(failure.failing_operation(), expected_operation);
    assert_eq!(failure.operand_provenance(), &provenance);
    assert_eq!(failure.violated_condition(), expected_condition);
    assert_eq!(failure.witness(), expected_witness);
    let (returned_operation, returned_provenance, returned_condition, returned_witness, children) =
        failure.into_parts();
    assert_eq!(returned_operation, expected_operation);
    assert_eq!(returned_provenance, provenance);
    assert_eq!(returned_condition, expected_condition);
    assert_eq!(returned_witness.as_deref(), expected_witness);
    assert!(children.is_empty());
}

#[test]
fn witness_variants_are_distinct() {
    let provenance = Provenance::new("i".into(), "r".into(), "d".into());
    let none = GraphFailure::new("op".into(), provenance.clone(), "c".into(), None, vec![]);
    let empty = GraphFailure::new(
        "op".into(),
        provenance.clone(),
        "c".into(),
        Some("".into()),
        vec![],
    );
    let present = GraphFailure::new(
        "op".into(),
        provenance,
        "c".into(),
        Some("x".into()),
        vec![],
    );
    assert_ne!(none, empty);
    assert_ne!(empty, present);
}
