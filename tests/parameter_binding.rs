use neco_funcgraph::{
    ApplicationIdentity, FunctionIdentity, GraphFailure, GraphRevision, ParameterBinding,
    ParameterBindingDeclaration, ParameterBindingFailure, ParameterBindingIdentity,
    ParameterIdentity, ParameterStoreRevision, Provenance,
};

const OPAQUE_VALUES: [&str; 5] = ["", " leading ", "line\nbreak", "Aa", "e\u{301}"];
const SHARED: (&str, &str, &str, &str) = ("binding", "function", "parameter", "store");
const CLONED: (&str, &str, &str, &str, &str, &str) = (
    "binding",
    "application",
    "parameter",
    "store",
    "origin",
    "origin-store",
);

fn shared(id: &str, owner: &str, parameter: &str, revision: &str) -> ParameterBinding {
    ParameterBinding::shared(
        ParameterBindingIdentity::new(id.into()),
        FunctionIdentity::new(owner.into()),
        ParameterIdentity::new(parameter.into()),
        ParameterStoreRevision::new(revision.into()),
    )
}

fn cloned(
    id: &str,
    owner: &str,
    parameter: &str,
    revision: &str,
    origin: &str,
    origin_revision: &str,
) -> ParameterBinding {
    ParameterBinding::cloned(
        ParameterBindingIdentity::new(id.into()),
        ApplicationIdentity::new(owner.into()),
        ParameterIdentity::new(parameter.into()),
        ParameterStoreRevision::new(revision.into()),
        ParameterBindingIdentity::new(origin.into()),
        ParameterStoreRevision::new(origin_revision.into()),
    )
}

fn assert_shared(
    binding: &ParameterBinding,
    id: &str,
    owner: &str,
    parameter: &str,
    revision: &str,
) {
    assert!(binding.is_shared());
    assert!(!binding.is_cloned());
    assert_eq!(binding.identity().as_str(), id);
    assert_eq!(binding.owner_function_identity().unwrap().as_str(), owner);
    assert_eq!(binding.parameter_identity().as_str(), parameter);
    assert_eq!(binding.value_revision().as_str(), revision);
    assert!(binding.owner_application_identity().is_none());
    assert!(binding.clone_origin_binding_identity().is_none());
    assert!(binding.clone_origin_revision().is_none());
}

fn assert_cloned(
    binding: &ParameterBinding,
    id: &str,
    owner: &str,
    parameter: &str,
    revision: &str,
    origin: &str,
    origin_revision: &str,
) {
    assert!(!binding.is_shared());
    assert!(binding.is_cloned());
    assert_eq!(binding.identity().as_str(), id);
    assert_eq!(
        binding.owner_application_identity().unwrap().as_str(),
        owner
    );
    assert_eq!(binding.parameter_identity().as_str(), parameter);
    assert_eq!(binding.value_revision().as_str(), revision);
    assert_eq!(
        binding.clone_origin_binding_identity().unwrap().as_str(),
        origin
    );
    assert_eq!(
        binding.clone_origin_revision().unwrap().as_str(),
        origin_revision
    );
    assert!(binding.owner_function_identity().is_none());
}

#[test]
fn shared_binding_preserves_each_opaque_field_independently() {
    let (id, owner, parameter, revision) = SHARED;
    for value in OPAQUE_VALUES {
        assert_shared(
            &shared(value, owner, parameter, revision),
            value,
            owner,
            parameter,
            revision,
        );
        assert_shared(
            &shared(id, value, parameter, revision),
            id,
            value,
            parameter,
            revision,
        );
        assert_shared(
            &shared(id, owner, value, revision),
            id,
            owner,
            value,
            revision,
        );
        assert_shared(
            &shared(id, owner, parameter, value),
            id,
            owner,
            parameter,
            value,
        );
    }
}

#[test]
fn cloned_binding_preserves_each_opaque_field_independently() {
    let (id, owner, parameter, revision, origin, origin_revision) = CLONED;
    for value in OPAQUE_VALUES {
        assert_cloned(
            &cloned(value, owner, parameter, revision, origin, origin_revision),
            value,
            owner,
            parameter,
            revision,
            origin,
            origin_revision,
        );
        assert_cloned(
            &cloned(id, value, parameter, revision, origin, origin_revision),
            id,
            value,
            parameter,
            revision,
            origin,
            origin_revision,
        );
        assert_cloned(
            &cloned(id, owner, value, revision, origin, origin_revision),
            id,
            owner,
            value,
            revision,
            origin,
            origin_revision,
        );
        assert_cloned(
            &cloned(id, owner, parameter, value, origin, origin_revision),
            id,
            owner,
            parameter,
            value,
            origin,
            origin_revision,
        );
        assert_cloned(
            &cloned(id, owner, parameter, revision, value, origin_revision),
            id,
            owner,
            parameter,
            revision,
            value,
            origin_revision,
        );
        assert_cloned(
            &cloned(id, owner, parameter, revision, origin, value),
            id,
            owner,
            parameter,
            revision,
            origin,
            value,
        );
    }
}

fn assert_declaration(
    declaration: ParameterBindingDeclaration,
    source: &str,
    result: &str,
    binding: &ParameterBinding,
) {
    assert_eq!(declaration.source_graph_revision().as_str(), source);
    assert_eq!(declaration.result_graph_revision().as_str(), result);
    assert_eq!(declaration.binding(), binding);
    let (returned_source, returned_result, returned_binding) = declaration.into_parts();
    assert_eq!(returned_source.as_str(), source);
    assert_eq!(returned_result.as_str(), result);
    assert_eq!(&returned_binding, binding);
}

#[test]
fn declaration_preserves_each_input_independently() {
    let binding = shared("binding", "function", "parameter", "store");
    for value in OPAQUE_VALUES {
        assert_declaration(
            ParameterBindingDeclaration::new(
                GraphRevision::new(value.into()),
                GraphRevision::new("result".into()),
                binding.clone(),
            ),
            value,
            "result",
            &binding,
        );
        assert_declaration(
            ParameterBindingDeclaration::new(
                GraphRevision::new("source".into()),
                GraphRevision::new(value.into()),
                binding.clone(),
            ),
            "source",
            value,
            &binding,
        );
        let changed = shared(value, "function", "parameter", "store");
        assert_declaration(
            ParameterBindingDeclaration::new(
                GraphRevision::new("source".into()),
                GraphRevision::new("result".into()),
                changed.clone(),
            ),
            "source",
            "result",
            &changed,
        );
    }
}

fn nested(label: &str) -> GraphFailure {
    GraphFailure::new(
        format!("operation-{label}"),
        Provenance::new(
            format!("source-{label}"),
            format!("revision-{label}"),
            format!("derivation-{label}"),
        ),
        format!("condition-{label}"),
        Some(format!("witness-{label}")),
        vec![],
    )
}

fn payload(
    operation: &str,
    source: &str,
    revision: &str,
    derivation: &str,
    condition: &str,
    witness: Option<&str>,
    children: Vec<GraphFailure>,
) -> GraphFailure {
    GraphFailure::new(
        operation.into(),
        Provenance::new(source.into(), revision.into(), derivation.into()),
        condition.into(),
        witness.map(str::to_owned),
        children,
    )
}

fn assert_wrapper(payload: GraphFailure) {
    let wrapper = ParameterBindingFailure::new(payload.clone());
    assert_eq!(wrapper.graph_failure(), &payload);
    assert_eq!(wrapper.to_string(), payload.to_string());
    assert_eq!(wrapper.clone().into_graph_failure(), payload);
    #[cfg(feature = "std")]
    {
        let source = std::error::Error::source(&wrapper).unwrap();
        let direct: &(dyn std::error::Error + 'static) = wrapper.graph_failure();
        assert_eq!(
            source as *const dyn std::error::Error as *const (),
            direct as *const dyn std::error::Error as *const ()
        );
    }
}

#[test]
fn failure_wrapper_preserves_opaque_payload_and_failure_tree() {
    for value in OPAQUE_VALUES {
        for failure in [
            payload(
                value,
                "source",
                "revision",
                "derivation",
                "condition",
                None,
                vec![],
            ),
            payload(
                "operation",
                value,
                "revision",
                "derivation",
                "condition",
                Some(""),
                vec![],
            ),
            payload(
                "operation",
                "source",
                value,
                "derivation",
                "condition",
                Some("witness"),
                vec![],
            ),
            payload(
                "operation",
                "source",
                "revision",
                value,
                "condition",
                None,
                vec![],
            ),
            payload(
                "operation",
                "source",
                "revision",
                "derivation",
                value,
                Some("witness"),
                vec![],
            ),
        ] {
            assert_wrapper(failure);
        }
    }
    let first = nested("first");
    let second = GraphFailure::new(
        "second".into(),
        Provenance::new(
            "second-source".into(),
            "second-revision".into(),
            "second-derivation".into(),
        ),
        "second-condition".into(),
        None,
        vec![nested("grandchild")],
    );
    assert_wrapper(payload(
        "operation",
        "source",
        "revision",
        "derivation",
        "condition",
        Some("witness"),
        vec![first.clone(), second.clone()],
    ));
    assert_wrapper(payload(
        "operation",
        "source",
        "revision",
        "derivation",
        "condition",
        Some("witness"),
        vec![second, first],
    ));
}
