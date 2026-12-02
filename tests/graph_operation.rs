use neco_funcgraph::{
    apply_function, bind_parameter, construct_graph, Application, ApplicationDeclaration,
    ApplicationIdentity, Connection, FunctionDefinition, FunctionIdentity, GraphDeclaration,
    GraphFailure, GraphRevision, ParameterBinding, ParameterBindingDeclaration,
    ParameterBindingIdentity, ParameterIdentity, ParameterStoreRevision, Product, ProductIdentity,
    Provenance, QualifiedRevision, Requirement, RequirementIdentity,
};

fn provenance(label: &str) -> Provenance {
    Provenance::new(label.into(), "revision".into(), "test".into())
}

fn complete_function() -> FunctionDefinition {
    FunctionDefinition::primitive(
        QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
            FunctionIdentity::new("function".into()),
            GraphRevision::new("function-revision".into()),
        ),
        vec![
            Requirement::new(
                RequirementIdentity::new("argument-a".into()),
                FunctionIdentity::new("function".into()),
                "number".into(),
                provenance("argument-a"),
            ),
            Requirement::new(
                RequirementIdentity::new("argument-b".into()),
                FunctionIdentity::new("function".into()),
                "number".into(),
                provenance("argument-b"),
            ),
        ],
        vec![
            ParameterIdentity::new("parameter-a".into()),
            ParameterIdentity::new("parameter-b".into()),
        ],
        Product::function_result(
            ProductIdentity::new("function-result".into()),
            FunctionIdentity::new("function".into()),
            "number".into(),
            provenance("function-result"),
        ),
        "primitive".into(),
        provenance("function"),
    )
}

fn complete_application() -> Application {
    Application::new(
        ApplicationIdentity::new("application".into()),
        complete_function().function_revision().clone(),
        vec![
            Connection::new(
                ProductIdentity::new("source-a".into()),
                RequirementIdentity::new("argument-a".into()),
            ),
            Connection::new(
                ProductIdentity::new("source-b".into()),
                RequirementIdentity::new("argument-b".into()),
            ),
        ],
        vec![
            (
                ParameterIdentity::new("parameter-a".into()),
                ParameterBindingIdentity::new("shared".into()),
            ),
            (
                ParameterIdentity::new("parameter-b".into()),
                ParameterBindingIdentity::new("cloned".into()),
            ),
        ],
        Product::application_result(
            ProductIdentity::new("application-result".into()),
            ApplicationIdentity::new("application".into()),
            "number".into(),
            provenance("application-result"),
        ),
        provenance("application"),
    )
}

fn base_graph() -> GraphDeclaration {
    GraphDeclaration::new(
        GraphRevision::new("graph-0".into()),
        vec![complete_function()],
        vec![],
        vec![
            Product::source(
                ProductIdentity::new("source-a".into()),
                "number".into(),
                provenance("source-a"),
            ),
            Product::source(
                ProductIdentity::new("source-b".into()),
                "number".into(),
                provenance("source-b"),
            ),
        ],
        vec![],
    )
}

fn complete_graph() -> GraphDeclaration {
    let shared = ParameterBinding::shared(
        ParameterBindingIdentity::new("shared".into()),
        FunctionIdentity::new("function".into()),
        ParameterIdentity::new("parameter-a".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let graph = bind_parameter(
        base_graph(),
        ParameterBindingDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-1".into()),
            shared,
        ),
    )
    .unwrap();
    let graph = apply_function(
        graph,
        ApplicationDeclaration::new(
            GraphRevision::new("graph-1".into()),
            GraphRevision::new("graph-2".into()),
            complete_application(),
        ),
    )
    .unwrap();
    bind_parameter(
        graph,
        ParameterBindingDeclaration::new(
            GraphRevision::new("graph-2".into()),
            GraphRevision::new("graph-3".into()),
            ParameterBinding::cloned(
                ParameterBindingIdentity::new("cloned".into()),
                ApplicationIdentity::new("application".into()),
                ParameterIdentity::new("parameter-b".into()),
                ParameterStoreRevision::new("store-0".into()),
                ParameterBindingIdentity::new("shared".into()),
                ParameterStoreRevision::new("store-0".into()),
            ),
        ),
    )
    .unwrap()
}

fn multiple_function_graph() -> GraphDeclaration {
    let function_a = FunctionDefinition::primitive(
        QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
            FunctionIdentity::new("function-a".into()),
            GraphRevision::new("function-a-revision".into()),
        ),
        vec![
            Requirement::new(
                RequirementIdentity::new("function-a-argument-a".into()),
                FunctionIdentity::new("function-a".into()),
                "number".into(),
                provenance("function-a-argument-a"),
            ),
            Requirement::new(
                RequirementIdentity::new("function-a-argument-b".into()),
                FunctionIdentity::new("function-a".into()),
                "number".into(),
                provenance("function-a-argument-b"),
            ),
        ],
        vec![
            ParameterIdentity::new("function-a-parameter-a".into()),
            ParameterIdentity::new("function-a-parameter-b".into()),
        ],
        Product::function_result(
            ProductIdentity::new("function-a-result".into()),
            FunctionIdentity::new("function-a".into()),
            "number".into(),
            provenance("function-a-result"),
        ),
        "function-a-primitive".into(),
        provenance("function-a"),
    );
    let function_z = FunctionDefinition::primitive(
        QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
            FunctionIdentity::new("function-z".into()),
            GraphRevision::new("function-z-revision".into()),
        ),
        vec![
            Requirement::new(
                RequirementIdentity::new("function-z-argument-a".into()),
                FunctionIdentity::new("function-z".into()),
                "number".into(),
                provenance("function-z-argument-a"),
            ),
            Requirement::new(
                RequirementIdentity::new("function-z-argument-b".into()),
                FunctionIdentity::new("function-z".into()),
                "number".into(),
                provenance("function-z-argument-b"),
            ),
        ],
        vec![
            ParameterIdentity::new("function-z-parameter-a".into()),
            ParameterIdentity::new("function-z-parameter-b".into()),
        ],
        Product::function_result(
            ProductIdentity::new("function-z-result".into()),
            FunctionIdentity::new("function-z".into()),
            "number".into(),
            provenance("function-z-result"),
        ),
        "function-z-primitive".into(),
        provenance("function-z"),
    );
    let application_a = Application::new(
        ApplicationIdentity::new("application-a".into()),
        function_a.function_revision().clone(),
        vec![
            Connection::new(
                ProductIdentity::new("source-a".into()),
                RequirementIdentity::new("function-a-argument-a".into()),
            ),
            Connection::new(
                ProductIdentity::new("source-b".into()),
                RequirementIdentity::new("function-a-argument-b".into()),
            ),
        ],
        vec![
            (
                ParameterIdentity::new("function-a-parameter-a".into()),
                ParameterBindingIdentity::new("shared-a".into()),
            ),
            (
                ParameterIdentity::new("function-a-parameter-b".into()),
                ParameterBindingIdentity::new("cloned-a".into()),
            ),
        ],
        Product::application_result(
            ProductIdentity::new("application-a-result".into()),
            ApplicationIdentity::new("application-a".into()),
            "number".into(),
            provenance("application-a-result"),
        ),
        provenance("application-a"),
    );
    GraphDeclaration::new(
        GraphRevision::new("graph-0".into()),
        vec![function_z, function_a],
        vec![application_a],
        vec![
            Product::source(
                ProductIdentity::new("source-a".into()),
                "number".into(),
                provenance("source-a"),
            ),
            Product::source(
                ProductIdentity::new("source-b".into()),
                "number".into(),
                provenance("source-b"),
            ),
        ],
        vec![
            ParameterBinding::shared(
                ParameterBindingIdentity::new("shared-a".into()),
                FunctionIdentity::new("function-a".into()),
                ParameterIdentity::new("function-a-parameter-a".into()),
                ParameterStoreRevision::new("store-a".into()),
            ),
            ParameterBinding::cloned(
                ParameterBindingIdentity::new("cloned-a".into()),
                ApplicationIdentity::new("application-a".into()),
                ParameterIdentity::new("function-a-parameter-b".into()),
                ParameterStoreRevision::new("store-a".into()),
                ParameterBindingIdentity::new("shared-a".into()),
                ParameterStoreRevision::new("store-a".into()),
            ),
        ],
    )
}

fn function_z_application() -> Application {
    let graph = multiple_function_graph();
    let function = graph
        .function_definitions()
        .iter()
        .find(|function| function.function_revision().identity().as_str() == "function-z")
        .unwrap();
    Application::new(
        ApplicationIdentity::new("application-z".into()),
        function.function_revision().clone(),
        vec![
            Connection::new(
                ProductIdentity::new("source-a".into()),
                RequirementIdentity::new("function-z-argument-a".into()),
            ),
            Connection::new(
                ProductIdentity::new("source-b".into()),
                RequirementIdentity::new("function-z-argument-b".into()),
            ),
        ],
        vec![
            (
                ParameterIdentity::new("function-z-parameter-a".into()),
                ParameterBindingIdentity::new("shared-z".into()),
            ),
            (
                ParameterIdentity::new("function-z-parameter-b".into()),
                ParameterBindingIdentity::new("cloned-z".into()),
            ),
        ],
        Product::application_result(
            ProductIdentity::new("application-z-result".into()),
            ApplicationIdentity::new("application-z".into()),
            "number".into(),
            provenance("application-z-result"),
        ),
        provenance("application-z"),
    )
}

fn assert_graph_failure(graph: GraphDeclaration, condition: &str, witness: &str) {
    let failure = construct_graph(graph).unwrap_err().into_graph_failure();
    assert_eq!(failure.violated_condition(), condition);
    assert_eq!(failure.witness(), Some(witness));
    assert_eq!(failure.failing_operation(), "construct_graph");
    assert!(failure.contributing_failures().is_empty());
}

fn assert_failure(
    failure: GraphFailure,
    operation: &str,
    condition: &str,
    witness: &str,
    provenance: Provenance,
) {
    assert_eq!(failure.failing_operation(), operation);
    assert_eq!(failure.violated_condition(), condition);
    assert_eq!(failure.witness(), Some(witness));
    assert_eq!(failure.operand_provenance(), &provenance);
    assert!(failure.contributing_failures().is_empty());
}

#[test]
fn shared_first_and_cloned_after_application_form_complete_graph() {
    let shared = ParameterBinding::shared(
        ParameterBindingIdentity::new("shared".into()),
        FunctionIdentity::new("function".into()),
        ParameterIdentity::new("parameter-a".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let after_shared = bind_parameter(
        base_graph(),
        ParameterBindingDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-1".into()),
            shared,
        ),
    )
    .unwrap();
    let after_application = apply_function(
        after_shared,
        ApplicationDeclaration::new(
            GraphRevision::new("graph-1".into()),
            GraphRevision::new("graph-2".into()),
            complete_application(),
        ),
    )
    .unwrap();
    let cloned = ParameterBinding::cloned(
        ParameterBindingIdentity::new("cloned".into()),
        ApplicationIdentity::new("application".into()),
        ParameterIdentity::new("parameter-b".into()),
        ParameterStoreRevision::new("store-0".into()),
        ParameterBindingIdentity::new("shared".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let complete = bind_parameter(
        after_application,
        ParameterBindingDeclaration::new(
            GraphRevision::new("graph-2".into()),
            GraphRevision::new("graph-3".into()),
            cloned,
        ),
    )
    .unwrap();
    assert_eq!(complete.function_definitions().len(), 1);
    assert_eq!(complete.source_products().len(), 2);
    assert_eq!(complete.applications().len(), 1);
    assert_eq!(complete.parameter_bindings().len(), 2);
    assert_eq!(
        construct_graph(complete).unwrap().revision().as_str(),
        "graph-3"
    );
}

#[test]
fn construct_graph_accepts_empty_graph() {
    let graph = GraphDeclaration::new(
        GraphRevision::new("empty".into()),
        vec![],
        vec![],
        vec![],
        vec![],
    );
    assert_eq!(construct_graph(graph.clone()), Ok(graph));
}

#[test]
fn duplicate_identity_failure_uses_canonical_provenance() {
    let function = |provenance_label: &str| {
        FunctionDefinition::primitive(
            QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
                FunctionIdentity::new("same".into()),
                GraphRevision::new(provenance_label.into()),
            ),
            vec![],
            vec![],
            Product::function_result(
                ProductIdentity::new(format!("result-{provenance_label}")),
                FunctionIdentity::new("same".into()),
                "domain".into(),
                provenance(provenance_label),
            ),
            "primitive".into(),
            provenance(provenance_label),
        )
    };
    let first = GraphDeclaration::new(
        GraphRevision::new("graph".into()),
        vec![function("one"), function("two")],
        vec![],
        vec![],
        vec![],
    );
    let second = GraphDeclaration::new(
        GraphRevision::new("graph".into()),
        vec![function("two"), function("one")],
        vec![],
        vec![],
        vec![],
    );
    let first = construct_graph(first).unwrap_err().into_graph_failure();
    let second = construct_graph(second).unwrap_err().into_graph_failure();
    assert_eq!(first, second);
    assert_eq!(first.operand_provenance().source_identity(), "same");
    assert_eq!(first.operand_provenance().source_revision(), "graph");
    assert_eq!(first.operand_provenance().derivation(), "construct_graph");
}

#[test]
fn identity_failure_matrix_covers_every_graph_identity() {
    let graph = complete_graph();
    let (revision, functions, applications, sources, bindings) = graph.clone().into_parts();
    let mut duplicate_functions = functions.clone();
    duplicate_functions.push(FunctionDefinition::primitive(
        QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
            FunctionIdentity::new("function".into()),
            GraphRevision::new("other-revision".into()),
        ),
        vec![],
        vec![],
        Product::function_result(
            ProductIdentity::new("other-function-result".into()),
            FunctionIdentity::new("function".into()),
            "number".into(),
            provenance("other-function"),
        ),
        "primitive".into(),
        provenance("other-function"),
    ));
    assert_graph_failure(
        GraphDeclaration::new(
            revision.clone(),
            duplicate_functions,
            applications.clone(),
            sources.clone(),
            bindings.clone(),
        ),
        "function identity must be unique",
        "function",
    );
    let mut duplicate_applications = applications.clone();
    duplicate_applications.push(applications[0].clone());
    assert_graph_failure(
        GraphDeclaration::new(
            revision.clone(),
            functions.clone(),
            duplicate_applications,
            sources.clone(),
            bindings.clone(),
        ),
        "application identity must be unique",
        "application",
    );
    let mut duplicate_sources = sources.clone();
    duplicate_sources.push(sources[0].clone());
    assert_graph_failure(
        GraphDeclaration::new(
            revision.clone(),
            functions.clone(),
            applications.clone(),
            duplicate_sources,
            bindings.clone(),
        ),
        "product identity must be unique",
        "source-a",
    );
    let duplicated_requirement_function = FunctionDefinition::primitive(
        complete_function().function_revision().clone(),
        vec![
            Requirement::new(
                RequirementIdentity::new("argument-a".into()),
                FunctionIdentity::new("function".into()),
                "number".into(),
                provenance("a-1"),
            ),
            Requirement::new(
                RequirementIdentity::new("argument-a".into()),
                FunctionIdentity::new("function".into()),
                "number".into(),
                provenance("a-2"),
            ),
        ],
        vec![ParameterIdentity::new("parameter-a".into())],
        complete_function().result_product().clone(),
        "primitive".into(),
        provenance("function"),
    );
    assert_graph_failure(
        GraphDeclaration::new(
            revision.clone(),
            vec![duplicated_requirement_function],
            vec![],
            sources.clone(),
            vec![],
        ),
        "requirement identity must be unique",
        "argument-a",
    );
    let duplicated_parameter_function = FunctionDefinition::primitive(
        complete_function().function_revision().clone(),
        vec![],
        vec![
            ParameterIdentity::new("parameter-a".into()),
            ParameterIdentity::new("parameter-a".into()),
        ],
        complete_function().result_product().clone(),
        "primitive".into(),
        provenance("function"),
    );
    assert_graph_failure(
        GraphDeclaration::new(
            revision.clone(),
            vec![duplicated_parameter_function],
            vec![],
            sources.clone(),
            vec![],
        ),
        "parameter identity must be unique",
        "parameter-a",
    );
    let mut duplicate_bindings = bindings.clone();
    duplicate_bindings.push(bindings[0].clone());
    assert_graph_failure(
        GraphDeclaration::new(
            revision,
            functions,
            applications,
            sources,
            duplicate_bindings,
        ),
        "parameter binding identity must be unique",
        "cloned",
    );
}

#[test]
fn application_assignment_failure_matrix_covers_connections_and_parameters() {
    let function = complete_function();
    let sources = base_graph().into_parts().3;
    let make = |connections, assignments, result_domain: &str| {
        GraphDeclaration::new(
            GraphRevision::new("graph".into()),
            vec![function.clone()],
            vec![Application::new(
                ApplicationIdentity::new("application".into()),
                function.function_revision().clone(),
                connections,
                assignments,
                Product::application_result(
                    ProductIdentity::new("application-result".into()),
                    ApplicationIdentity::new("application".into()),
                    result_domain.into(),
                    provenance("application-result"),
                ),
                provenance("application"),
            )],
            sources.clone(),
            vec![],
        )
    };
    let connection_a = Connection::new(
        ProductIdentity::new("source-a".into()),
        RequirementIdentity::new("argument-a".into()),
    );
    let connection_b = Connection::new(
        ProductIdentity::new("source-b".into()),
        RequirementIdentity::new("argument-b".into()),
    );
    let assignment_a = (
        ParameterIdentity::new("parameter-a".into()),
        ParameterBindingIdentity::new("future-a".into()),
    );
    let assignment_b = (
        ParameterIdentity::new("parameter-b".into()),
        ParameterBindingIdentity::new("future-b".into()),
    );
    assert_graph_failure(
        make(
            vec![connection_a.clone()],
            vec![assignment_a.clone(), assignment_b.clone()],
            "number",
        ),
        "argument connection is missing",
        "argument-b",
    );
    assert_graph_failure(
        make(
            vec![
                connection_a.clone(),
                connection_a.clone(),
                connection_b.clone(),
            ],
            vec![assignment_a.clone(), assignment_b.clone()],
            "number",
        ),
        "argument connection must occur once",
        "argument-a",
    );
    assert_graph_failure(
        make(
            vec![
                connection_a.clone(),
                connection_b.clone(),
                Connection::new(
                    ProductIdentity::new("source-a".into()),
                    RequirementIdentity::new("extra".into()),
                ),
            ],
            vec![assignment_a.clone(), assignment_b.clone()],
            "number",
        ),
        "argument connection must not reference an additional requirement",
        "extra",
    );
    assert_graph_failure(
        make(
            vec![
                Connection::new(
                    ProductIdentity::new("missing".into()),
                    RequirementIdentity::new("argument-a".into()),
                ),
                connection_b.clone(),
            ],
            vec![assignment_a.clone(), assignment_b.clone()],
            "number",
        ),
        "argument connection producer product must resolve",
        "missing",
    );
    assert_graph_failure(
        make(
            vec![
                Connection::new(
                    ProductIdentity::new("function-result".into()),
                    RequirementIdentity::new("argument-a".into()),
                ),
                connection_b.clone(),
            ],
            vec![assignment_a.clone(), assignment_b.clone()],
            "number",
        ),
        "function result product must not be an argument connection producer",
        "function-result",
    );
    let wrong_domain_sources = vec![
        Product::source(
            ProductIdentity::new("source-a".into()),
            "wrong".into(),
            provenance("source-a"),
        ),
        Product::source(
            ProductIdentity::new("source-b".into()),
            "number".into(),
            provenance("source-b"),
        ),
    ];
    let mut wrong_domain = make(
        vec![connection_a.clone(), connection_b.clone()],
        vec![assignment_a.clone(), assignment_b.clone()],
        "number",
    );
    let (revision, definitions, applications, _, bindings) = wrong_domain.into_parts();
    wrong_domain = GraphDeclaration::new(
        revision,
        definitions,
        applications,
        wrong_domain_sources,
        bindings,
    );
    assert_graph_failure(
        wrong_domain,
        "argument connection producer and requirement domains must match",
        "argument-a",
    );
    assert_graph_failure(
        make(
            vec![connection_a.clone(), connection_b.clone()],
            vec![assignment_a.clone(), assignment_b.clone()],
            "wrong",
        ),
        "application result product domain must equal function result product domain",
        "application",
    );
    assert_graph_failure(
        make(
            vec![connection_a.clone(), connection_b.clone()],
            vec![assignment_a.clone()],
            "number",
        ),
        "parameter assignment is missing",
        "parameter-b",
    );
    assert_graph_failure(
        make(
            vec![connection_a.clone(), connection_b.clone()],
            vec![
                assignment_a.clone(),
                assignment_a.clone(),
                assignment_b.clone(),
            ],
            "number",
        ),
        "parameter assignment must occur once",
        "parameter-a",
    );
    assert_graph_failure(
        make(
            vec![connection_a, connection_b],
            vec![
                assignment_a,
                assignment_b,
                (
                    ParameterIdentity::new("extra".into()),
                    ParameterBindingIdentity::new("future".into()),
                ),
            ],
            "number",
        ),
        "parameter assignment must not reference an additional parameter",
        "extra",
    );
}

#[test]
fn owner_function_resolution_and_binding_failure_matrix() {
    let sources = base_graph().into_parts().3;
    let wrong_function_owner = FunctionDefinition::primitive(
        complete_function().function_revision().clone(),
        vec![],
        vec![],
        Product::function_result(
            ProductIdentity::new("function-result".into()),
            FunctionIdentity::new("other".into()),
            "number".into(),
            provenance("function-result"),
        ),
        "primitive".into(),
        provenance("function"),
    );
    assert_graph_failure(
        GraphDeclaration::new(
            GraphRevision::new("graph".into()),
            vec![wrong_function_owner],
            vec![],
            sources.clone(),
            vec![],
        ),
        "function result product owner must equal containing function identity",
        "function",
    );
    let wrong_requirement_owner = FunctionDefinition::primitive(
        complete_function().function_revision().clone(),
        vec![Requirement::new(
            RequirementIdentity::new("argument".into()),
            FunctionIdentity::new("other".into()),
            "number".into(),
            provenance("argument"),
        )],
        vec![],
        complete_function().result_product().clone(),
        "primitive".into(),
        provenance("function"),
    );
    assert_graph_failure(
        GraphDeclaration::new(
            GraphRevision::new("graph".into()),
            vec![wrong_requirement_owner],
            vec![],
            sources.clone(),
            vec![],
        ),
        "requirement owner must equal containing function identity",
        "function",
    );
    let unknown_function_application = Application::new(
        ApplicationIdentity::new("application".into()),
        QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
            FunctionIdentity::new("missing".into()),
            GraphRevision::new("revision".into()),
        ),
        vec![],
        vec![],
        Product::application_result(
            ProductIdentity::new("application-result".into()),
            ApplicationIdentity::new("application".into()),
            "number".into(),
            provenance("application-result"),
        ),
        provenance("application"),
    );
    assert_graph_failure(
        GraphDeclaration::new(
            GraphRevision::new("graph".into()),
            vec![complete_function()],
            vec![unknown_function_application],
            sources.clone(),
            vec![],
        ),
        "application function identity must resolve",
        "missing",
    );
    let wrong_revision_application = Application::new(
        ApplicationIdentity::new("application".into()),
        QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
            FunctionIdentity::new("function".into()),
            GraphRevision::new("wrong".into()),
        ),
        vec![],
        vec![],
        Product::application_result(
            ProductIdentity::new("application-result".into()),
            ApplicationIdentity::new("application".into()),
            "number".into(),
            provenance("application-result"),
        ),
        provenance("application"),
    );
    assert_graph_failure(
        GraphDeclaration::new(
            GraphRevision::new("graph".into()),
            vec![complete_function()],
            vec![wrong_revision_application],
            sources.clone(),
            vec![],
        ),
        "application function revision must equal function definition revision",
        "wrong",
    );
    let wrong_application_owner = Application::new(
        ApplicationIdentity::new("application".into()),
        complete_function().function_revision().clone(),
        vec![],
        vec![],
        Product::application_result(
            ProductIdentity::new("application-result".into()),
            ApplicationIdentity::new("other".into()),
            "number".into(),
            provenance("application-result"),
        ),
        provenance("application"),
    );
    assert_graph_failure(
        GraphDeclaration::new(
            GraphRevision::new("graph".into()),
            vec![complete_function()],
            vec![wrong_application_owner],
            sources.clone(),
            vec![],
        ),
        "application result product owner must equal containing application identity",
        "application",
    );

    let (revision, functions, applications, full_sources, bindings) = complete_graph().into_parts();
    let mut bad_shared = bindings.clone();
    let shared_index = bad_shared
        .iter()
        .position(|binding| binding.is_shared())
        .unwrap();
    bad_shared[shared_index] = ParameterBinding::shared(
        ParameterBindingIdentity::new("shared".into()),
        FunctionIdentity::new("other".into()),
        ParameterIdentity::new("parameter-a".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    assert_graph_failure(
        GraphDeclaration::new(
            revision.clone(),
            functions.clone(),
            applications.clone(),
            full_sources.clone(),
            bad_shared,
        ),
        "shared binding owner function must resolve",
        "other",
    );
    let mut self_origin = bindings.clone();
    let cloned_index = self_origin
        .iter()
        .position(|binding| binding.is_cloned())
        .unwrap();
    self_origin[cloned_index] = ParameterBinding::cloned(
        ParameterBindingIdentity::new("cloned".into()),
        ApplicationIdentity::new("application".into()),
        ParameterIdentity::new("parameter-b".into()),
        ParameterStoreRevision::new("store-0".into()),
        ParameterBindingIdentity::new("cloned".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let failure = construct_graph(GraphDeclaration::new(
        revision.clone(),
        functions.clone(),
        applications.clone(),
        full_sources.clone(),
        self_origin,
    ))
    .unwrap_err()
    .into_graph_failure();
    assert_failure(
        failure,
        "construct_graph",
        "cloned binding origin identity must identify another binding",
        "cloned",
        Provenance::new("cloned".into(), "store-0".into(), "construct_graph".into()),
    );
    let mut missing_origin = bindings.clone();
    missing_origin[cloned_index] = ParameterBinding::cloned(
        ParameterBindingIdentity::new("cloned".into()),
        ApplicationIdentity::new("application".into()),
        ParameterIdentity::new("parameter-b".into()),
        ParameterStoreRevision::new("store-0".into()),
        ParameterBindingIdentity::new("missing".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    assert_graph_failure(
        GraphDeclaration::new(
            revision.clone(),
            functions.clone(),
            applications.clone(),
            full_sources.clone(),
            missing_origin,
        ),
        "cloned binding origin identity must resolve",
        "missing",
    );
    let mut wrong_origin_revision = bindings;
    wrong_origin_revision[cloned_index] = ParameterBinding::cloned(
        ParameterBindingIdentity::new("cloned".into()),
        ApplicationIdentity::new("application".into()),
        ParameterIdentity::new("parameter-b".into()),
        ParameterStoreRevision::new("store-0".into()),
        ParameterBindingIdentity::new("shared".into()),
        ParameterStoreRevision::new("wrong".into()),
    );
    assert_graph_failure(
        GraphDeclaration::new(
            revision,
            functions,
            applications,
            full_sources,
            wrong_origin_revision,
        ),
        "cloned binding origin revision must equal origin value revision",
        "wrong",
    );
}

#[test]
fn application_reuse_and_input_collections_are_preserved() {
    let shared = ParameterBinding::shared(
        ParameterBindingIdentity::new("shared".into()),
        FunctionIdentity::new("function".into()),
        ParameterIdentity::new("parameter-a".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let graph = bind_parameter(
        base_graph(),
        ParameterBindingDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-1".into()),
            shared,
        ),
    )
    .unwrap();
    let first = apply_function(
        graph,
        ApplicationDeclaration::new(
            GraphRevision::new("graph-1".into()),
            GraphRevision::new("graph-2".into()),
            complete_application(),
        ),
    )
    .unwrap();
    let first = bind_parameter(
        first,
        ParameterBindingDeclaration::new(
            GraphRevision::new("graph-2".into()),
            GraphRevision::new("graph-3".into()),
            ParameterBinding::cloned(
                ParameterBindingIdentity::new("cloned".into()),
                ApplicationIdentity::new("application".into()),
                ParameterIdentity::new("parameter-b".into()),
                ParameterStoreRevision::new("store-0".into()),
                ParameterBindingIdentity::new("shared".into()),
                ParameterStoreRevision::new("store-0".into()),
            ),
        ),
    )
    .unwrap();
    let second = Application::new(
        ApplicationIdentity::new("application-2".into()),
        complete_function().function_revision().clone(),
        vec![
            Connection::new(
                ProductIdentity::new("source-a".into()),
                RequirementIdentity::new("argument-a".into()),
            ),
            Connection::new(
                ProductIdentity::new("application-result".into()),
                RequirementIdentity::new("argument-b".into()),
            ),
        ],
        vec![
            (
                ParameterIdentity::new("parameter-a".into()),
                ParameterBindingIdentity::new("shared".into()),
            ),
            (
                ParameterIdentity::new("parameter-b".into()),
                ParameterBindingIdentity::new("cloned-2".into()),
            ),
        ],
        Product::application_result(
            ProductIdentity::new("application-result-2".into()),
            ApplicationIdentity::new("application-2".into()),
            "number".into(),
            provenance("application-result-2"),
        ),
        provenance("application-2"),
    );
    let second = apply_function(
        first,
        ApplicationDeclaration::new(
            GraphRevision::new("graph-3".into()),
            GraphRevision::new("graph-4".into()),
            second,
        ),
    )
    .unwrap();
    let complete = bind_parameter(
        second,
        ParameterBindingDeclaration::new(
            GraphRevision::new("graph-4".into()),
            GraphRevision::new("graph-5".into()),
            ParameterBinding::cloned(
                ParameterBindingIdentity::new("cloned-2".into()),
                ApplicationIdentity::new("application-2".into()),
                ParameterIdentity::new("parameter-b".into()),
                ParameterStoreRevision::new("store-0".into()),
                ParameterBindingIdentity::new("shared".into()),
                ParameterStoreRevision::new("store-0".into()),
            ),
        ),
    )
    .unwrap();
    assert_eq!(complete.function_definitions().len(), 1);
    assert_eq!(complete.source_products().len(), 2);
    assert_eq!(complete.applications().len(), 2);
    assert_eq!(complete.parameter_bindings().len(), 3);
    assert!(construct_graph(complete).is_ok());
}

#[test]
fn function_definition_reuse_keeps_one_function_identity_with_distinct_application_identities() {
    let function = FunctionDefinition::primitive(
        QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
            FunctionIdentity::new("shared-function".into()),
            GraphRevision::new("shared-function-revision".into()),
        ),
        vec![
            Requirement::new(
                RequirementIdentity::new("argument-a".into()),
                FunctionIdentity::new("shared-function".into()),
                "number".into(),
                provenance("argument-a"),
            ),
            Requirement::new(
                RequirementIdentity::new("argument-b".into()),
                FunctionIdentity::new("shared-function".into()),
                "number".into(),
                provenance("argument-b"),
            ),
        ],
        vec![
            ParameterIdentity::new("parameter-a".into()),
            ParameterIdentity::new("parameter-b".into()),
        ],
        Product::function_result(
            ProductIdentity::new("function-result".into()),
            FunctionIdentity::new("shared-function".into()),
            "number".into(),
            provenance("function-result"),
        ),
        "shared-function-primitive".into(),
        provenance("shared-function"),
    );
    let application_1 = Application::new(
        ApplicationIdentity::new("application-1".into()),
        function.function_revision().clone(),
        vec![
            Connection::new(
                ProductIdentity::new("source-a".into()),
                RequirementIdentity::new("argument-a".into()),
            ),
            Connection::new(
                ProductIdentity::new("source-b".into()),
                RequirementIdentity::new("argument-b".into()),
            ),
        ],
        vec![
            (
                ParameterIdentity::new("parameter-a".into()),
                ParameterBindingIdentity::new("shared".into()),
            ),
            (
                ParameterIdentity::new("parameter-b".into()),
                ParameterBindingIdentity::new("cloned-1".into()),
            ),
        ],
        Product::application_result(
            ProductIdentity::new("application-1-result".into()),
            ApplicationIdentity::new("application-1".into()),
            "number".into(),
            provenance("application-1-result"),
        ),
        provenance("application-1"),
    );
    let application_2 = Application::new(
        ApplicationIdentity::new("application-2".into()),
        function.function_revision().clone(),
        vec![
            Connection::new(
                ProductIdentity::new("source-a".into()),
                RequirementIdentity::new("argument-a".into()),
            ),
            Connection::new(
                ProductIdentity::new("source-b".into()),
                RequirementIdentity::new("argument-b".into()),
            ),
        ],
        vec![
            (
                ParameterIdentity::new("parameter-a".into()),
                ParameterBindingIdentity::new("shared".into()),
            ),
            (
                ParameterIdentity::new("parameter-b".into()),
                ParameterBindingIdentity::new("cloned-2".into()),
            ),
        ],
        Product::application_result(
            ProductIdentity::new("application-2-result".into()),
            ApplicationIdentity::new("application-2".into()),
            "number".into(),
            provenance("application-2-result"),
        ),
        provenance("application-2"),
    );
    let shared = ParameterBinding::shared(
        ParameterBindingIdentity::new("shared".into()),
        FunctionIdentity::new("shared-function".into()),
        ParameterIdentity::new("parameter-a".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let cloned_1 = ParameterBinding::cloned(
        ParameterBindingIdentity::new("cloned-1".into()),
        ApplicationIdentity::new("application-1".into()),
        ParameterIdentity::new("parameter-b".into()),
        ParameterStoreRevision::new("store-0".into()),
        ParameterBindingIdentity::new("shared".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let cloned_2 = ParameterBinding::cloned(
        ParameterBindingIdentity::new("cloned-2".into()),
        ApplicationIdentity::new("application-2".into()),
        ParameterIdentity::new("parameter-b".into()),
        ParameterStoreRevision::new("store-0".into()),
        ParameterBindingIdentity::new("shared".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let graph = GraphDeclaration::new(
        GraphRevision::new("graph-0".into()),
        vec![function],
        vec![application_1, application_2],
        vec![
            Product::source(
                ProductIdentity::new("source-a".into()),
                "number".into(),
                provenance("source-a"),
            ),
            Product::source(
                ProductIdentity::new("source-b".into()),
                "number".into(),
                provenance("source-b"),
            ),
        ],
        vec![shared, cloned_1, cloned_2],
    );
    let constructed = construct_graph(graph.clone()).unwrap();
    assert_eq!(constructed, graph);

    assert_eq!(constructed.function_definitions().len(), 1);
    let expected_function_revision = QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
        FunctionIdentity::new("shared-function".into()),
        GraphRevision::new("shared-function-revision".into()),
    );
    assert_eq!(
        constructed.function_definitions()[0]
            .function_revision()
            .identity(),
        &FunctionIdentity::new("shared-function".into())
    );
    assert_eq!(
        constructed.function_definitions()[0].function_revision(),
        &expected_function_revision
    );

    assert_eq!(constructed.applications().len(), 2);
    let found_application_1 = constructed
        .applications()
        .iter()
        .find(|application| application.identity().as_str() == "application-1")
        .unwrap();
    let found_application_2 = constructed
        .applications()
        .iter()
        .find(|application| application.identity().as_str() == "application-2")
        .unwrap();
    assert_ne!(
        found_application_1.identity(),
        found_application_2.identity()
    );
    assert_eq!(
        found_application_1.identity(),
        &ApplicationIdentity::new("application-1".into())
    );
    assert_eq!(
        found_application_2.identity(),
        &ApplicationIdentity::new("application-2".into())
    );
    assert_ne!(
        found_application_1.result_product().identity(),
        found_application_2.result_product().identity()
    );
    assert_eq!(
        found_application_1.result_product().identity(),
        &ProductIdentity::new("application-1-result".into())
    );
    assert_eq!(
        found_application_2.result_product().identity(),
        &ProductIdentity::new("application-2-result".into())
    );
    assert_eq!(
        found_application_1.function_revision(),
        &expected_function_revision
    );
    assert_eq!(
        found_application_2.function_revision(),
        &expected_function_revision
    );
    assert_eq!(
        found_application_1.function_revision(),
        found_application_2.function_revision()
    );

    let expected_connections = vec![
        Connection::new(
            ProductIdentity::new("source-a".into()),
            RequirementIdentity::new("argument-a".into()),
        ),
        Connection::new(
            ProductIdentity::new("source-b".into()),
            RequirementIdentity::new("argument-b".into()),
        ),
    ];
    assert_eq!(
        found_application_1.argument_connections(),
        expected_connections.as_slice()
    );
    assert_eq!(
        found_application_2.argument_connections(),
        expected_connections.as_slice()
    );

    let expected_parameter_assignments_1 = vec![
        (
            ParameterIdentity::new("parameter-a".into()),
            ParameterBindingIdentity::new("shared".into()),
        ),
        (
            ParameterIdentity::new("parameter-b".into()),
            ParameterBindingIdentity::new("cloned-1".into()),
        ),
    ];
    let expected_parameter_assignments_2 = vec![
        (
            ParameterIdentity::new("parameter-a".into()),
            ParameterBindingIdentity::new("shared".into()),
        ),
        (
            ParameterIdentity::new("parameter-b".into()),
            ParameterBindingIdentity::new("cloned-2".into()),
        ),
    ];
    assert_eq!(
        found_application_1.parameter_assignments(),
        expected_parameter_assignments_1.as_slice()
    );
    assert_eq!(
        found_application_2.parameter_assignments(),
        expected_parameter_assignments_2.as_slice()
    );

    let application_2_with_duplicated_result_identity = Application::new(
        ApplicationIdentity::new("application-2".into()),
        found_application_2.function_revision().clone(),
        found_application_2.argument_connections().to_vec(),
        found_application_2.parameter_assignments().to_vec(),
        Product::application_result(
            ProductIdentity::new("application-1-result".into()),
            ApplicationIdentity::new("application-2".into()),
            "number".into(),
            provenance("application-2-result"),
        ),
        provenance("application-2"),
    );
    assert_graph_failure(
        GraphDeclaration::new(
            constructed.revision().clone(),
            constructed.function_definitions().to_vec(),
            vec![
                found_application_1.clone(),
                application_2_with_duplicated_result_identity,
            ],
            constructed.source_products().to_vec(),
            constructed.parameter_bindings().to_vec(),
        ),
        "product identity must be unique",
        "application-1-result",
    );
}

#[test]
fn equal_revisions_with_different_inputs_do_not_share_graph_state() {
    let first = apply_function(
        base_graph(),
        ApplicationDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-1".into()),
            complete_application(),
        ),
    )
    .unwrap();
    let (revision, functions, applications, mut sources, bindings) = base_graph().into_parts();
    sources.push(Product::source(
        ProductIdentity::new("source-c".into()),
        "number".into(),
        provenance("source-c"),
    ));
    let second = apply_function(
        GraphDeclaration::new(revision, functions, applications, sources, bindings),
        ApplicationDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-1".into()),
            complete_application(),
        ),
    )
    .unwrap();
    assert_eq!(first.source_products().len(), 2);
    assert_eq!(second.source_products().len(), 3);
    assert!(second
        .source_products()
        .iter()
        .any(|product| product.identity().as_str() == "source-c"));
}

#[test]
fn revision_failures_and_existing_structure_failure_keep_five_part_failure() {
    let revision_mismatch = apply_function(
        base_graph(),
        ApplicationDeclaration::new(
            GraphRevision::new("other".into()),
            GraphRevision::new("graph-1".into()),
            complete_application(),
        ),
    )
    .unwrap_err()
    .into_graph_failure();
    assert_failure(
        revision_mismatch,
        "apply_function",
        "input graph revision must equal request source revision",
        "expected:5:other;actual:7:graph-0",
        provenance("application"),
    );

    let same_revision = apply_function(
        base_graph(),
        ApplicationDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-0".into()),
            complete_application(),
        ),
    )
    .unwrap_err()
    .into_graph_failure();
    assert_eq!(same_revision.failing_operation(), "apply_function");
    assert_eq!(
        same_revision.violated_condition(),
        "result graph revision must differ from source revision"
    );
    assert!(same_revision.witness().is_some());
    assert!(same_revision.contributing_failures().is_empty());

    let invalid = GraphDeclaration::new(
        GraphRevision::new("graph-0".into()),
        vec![complete_function()],
        vec![],
        vec![Product::application_result(
            ProductIdentity::new("misplaced".into()),
            ApplicationIdentity::new("application".into()),
            "number".into(),
            provenance("misplaced"),
        )],
        vec![],
    );
    let failure = apply_function(
        invalid,
        ApplicationDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-1".into()),
            complete_application(),
        ),
    )
    .unwrap_err()
    .into_graph_failure();
    assert_eq!(failure.failing_operation(), "apply_function");
    assert_eq!(
        failure.violated_condition(),
        "source product collection may contain source products only"
    );
    assert_eq!(failure.operand_provenance(), &provenance("misplaced"));

    let construction_failure = construct_graph(GraphDeclaration::new(
        GraphRevision::new("graph-0".into()),
        vec![complete_function()],
        vec![],
        vec![Product::application_result(
            ProductIdentity::new("misplaced".into()),
            ApplicationIdentity::new("application".into()),
            "number".into(),
            provenance("misplaced"),
        )],
        vec![],
    ))
    .unwrap_err()
    .into_graph_failure();
    assert_eq!(construction_failure.failing_operation(), "construct_graph");
    assert!(construction_failure.witness().is_some());
    assert!(construction_failure.contributing_failures().is_empty());

    let binding_failure = bind_parameter(
        base_graph(),
        ParameterBindingDeclaration::new(
            GraphRevision::new("other".into()),
            GraphRevision::new("graph-1".into()),
            ParameterBinding::shared(
                ParameterBindingIdentity::new("shared".into()),
                FunctionIdentity::new("function".into()),
                ParameterIdentity::new("parameter-a".into()),
                ParameterStoreRevision::new("store-0".into()),
            ),
        ),
    )
    .unwrap_err()
    .into_graph_failure();
    assert_eq!(binding_failure.failing_operation(), "bind_parameter");
    assert_eq!(
        binding_failure.operand_provenance().source_identity(),
        "shared"
    );
    assert_eq!(
        binding_failure.operand_provenance().derivation(),
        "bind_parameter"
    );
    assert_eq!(
        binding_failure.witness(),
        Some("expected:5:other;actual:7:graph-0")
    );
    let binding_same_revision = bind_parameter(
        base_graph(),
        ParameterBindingDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-0".into()),
            ParameterBinding::shared(
                ParameterBindingIdentity::new("shared".into()),
                FunctionIdentity::new("function".into()),
                ParameterIdentity::new("parameter-a".into()),
                ParameterStoreRevision::new("store-0".into()),
            ),
        ),
    )
    .unwrap_err()
    .into_graph_failure();
    assert_eq!(
        binding_same_revision.violated_condition(),
        "result graph revision must differ from source revision"
    );
}

#[test]
fn revision_mismatch_witness_is_byte_length_prefixed_and_injective() {
    let graph_with_revision = |revision: &str| {
        let (_, functions, applications, sources, bindings) = base_graph().into_parts();
        GraphDeclaration::new(
            GraphRevision::new(revision.into()),
            functions,
            applications,
            sources,
            bindings,
        )
    };
    let apply_left = apply_function(
        graph_with_revision("b;actual:c"),
        ApplicationDeclaration::new(
            GraphRevision::new("a".into()),
            GraphRevision::new("result".into()),
            complete_application(),
        ),
    )
    .unwrap_err()
    .into_graph_failure();
    let apply_right = apply_function(
        graph_with_revision("c"),
        ApplicationDeclaration::new(
            GraphRevision::new("a;actual:b".into()),
            GraphRevision::new("result".into()),
            complete_application(),
        ),
    )
    .unwrap_err()
    .into_graph_failure();
    assert_eq!(
        apply_left.witness(),
        Some("expected:1:a;actual:10:b;actual:c")
    );
    assert_eq!(
        apply_right.witness(),
        Some("expected:10:a;actual:b;actual:1:c")
    );
    assert_ne!(apply_left.witness(), apply_right.witness());

    let bind_left = bind_parameter(
        graph_with_revision("b;actual:c"),
        ParameterBindingDeclaration::new(
            GraphRevision::new("a".into()),
            GraphRevision::new("result".into()),
            ParameterBinding::shared(
                ParameterBindingIdentity::new("shared".into()),
                FunctionIdentity::new("function".into()),
                ParameterIdentity::new("parameter-a".into()),
                ParameterStoreRevision::new("store-0".into()),
            ),
        ),
    )
    .unwrap_err()
    .into_graph_failure();
    let bind_right = bind_parameter(
        graph_with_revision("c"),
        ParameterBindingDeclaration::new(
            GraphRevision::new("a;actual:b".into()),
            GraphRevision::new("result".into()),
            ParameterBinding::shared(
                ParameterBindingIdentity::new("shared".into()),
                FunctionIdentity::new("function".into()),
                ParameterIdentity::new("parameter-a".into()),
                ParameterStoreRevision::new("store-0".into()),
            ),
        ),
    )
    .unwrap_err()
    .into_graph_failure();
    assert_eq!(bind_left.witness(), apply_left.witness());
    assert_eq!(bind_right.witness(), apply_right.witness());

    let multibyte = apply_function(
        base_graph(),
        ApplicationDeclaration::new(
            GraphRevision::new("猫".into()),
            GraphRevision::new("result".into()),
            complete_application(),
        ),
    )
    .unwrap_err()
    .into_graph_failure();
    assert_eq!(multibyte.witness(), Some("expected:3:猫;actual:7:graph-0"));
}

#[test]
fn complete_graph_rejects_unresolved_binding_reference() {
    let (_, functions, applications, sources, mut bindings) = complete_graph().into_parts();
    bindings.retain(|binding| binding.identity().as_str() != "cloned");
    let failure = construct_graph(GraphDeclaration::new(
        GraphRevision::new("graph".into()),
        functions,
        applications,
        sources,
        bindings,
    ))
    .unwrap_err()
    .into_graph_failure();
    assert_failure(
        failure,
        "construct_graph",
        "parameter binding identity must resolve",
        "cloned",
        provenance("application"),
    );
}

#[test]
fn shared_and_resolved_binding_assignment_mismatches_are_rejected() {
    let graph = apply_function(
        base_graph(),
        ApplicationDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-1".into()),
            complete_application(),
        ),
    )
    .unwrap();
    let failure = bind_parameter(
        graph,
        ParameterBindingDeclaration::new(
            GraphRevision::new("graph-1".into()),
            GraphRevision::new("graph-2".into()),
            ParameterBinding::shared(
                ParameterBindingIdentity::new("shared".into()),
                FunctionIdentity::new("function".into()),
                ParameterIdentity::new("parameter-b".into()),
                ParameterStoreRevision::new("store-0".into()),
            ),
        ),
    )
    .unwrap_err()
    .into_graph_failure();
    assert_failure(
        failure,
        "bind_parameter",
        "binding parameter and owner must match assignment",
        "shared",
        provenance("application"),
    );

    let second_function = FunctionDefinition::primitive(
        QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
            FunctionIdentity::new("function-2".into()),
            GraphRevision::new("function-revision".into()),
        ),
        vec![
            Requirement::new(
                RequirementIdentity::new("argument-c".into()),
                FunctionIdentity::new("function-2".into()),
                "number".into(),
                provenance("argument-c"),
            ),
            Requirement::new(
                RequirementIdentity::new("argument-d".into()),
                FunctionIdentity::new("function-2".into()),
                "number".into(),
                provenance("argument-d"),
            ),
        ],
        vec![
            ParameterIdentity::new("parameter-c".into()),
            ParameterIdentity::new("parameter-d".into()),
        ],
        Product::function_result(
            ProductIdentity::new("function-2-result".into()),
            FunctionIdentity::new("function-2".into()),
            "number".into(),
            provenance("function-2-result"),
        ),
        "primitive-2".into(),
        provenance("function-2"),
    );
    let mut graph = base_graph();
    let (revision, mut functions, applications, sources, bindings) = graph.into_parts();
    functions.push(second_function);
    graph = GraphDeclaration::new(revision, functions, applications, sources, bindings);
    let graph = apply_function(
        graph,
        ApplicationDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-1".into()),
            complete_application(),
        ),
    )
    .unwrap();
    let failure = bind_parameter(
        graph,
        ParameterBindingDeclaration::new(
            GraphRevision::new("graph-1".into()),
            GraphRevision::new("graph-2".into()),
            ParameterBinding::shared(
                ParameterBindingIdentity::new("shared".into()),
                FunctionIdentity::new("function-2".into()),
                ParameterIdentity::new("parameter-c".into()),
                ParameterStoreRevision::new("store-0".into()),
            ),
        ),
    )
    .unwrap_err()
    .into_graph_failure();
    assert_failure(
        failure,
        "bind_parameter",
        "binding parameter and owner must match assignment",
        "shared",
        provenance("application"),
    );
}

#[test]
fn cloned_binding_owner_and_owner_function_parameter_mismatches_are_rejected() {
    let shared = ParameterBinding::shared(
        ParameterBindingIdentity::new("shared".into()),
        FunctionIdentity::new("function".into()),
        ParameterIdentity::new("parameter-a".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let missing_owner = ParameterBinding::cloned(
        ParameterBindingIdentity::new("cloned".into()),
        ApplicationIdentity::new("missing".into()),
        ParameterIdentity::new("parameter-b".into()),
        ParameterStoreRevision::new("store-0".into()),
        ParameterBindingIdentity::new("shared".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let failure = construct_graph(GraphDeclaration::new(
        GraphRevision::new("graph".into()),
        vec![complete_function()],
        vec![],
        base_graph().into_parts().3,
        vec![shared.clone(), missing_owner],
    ))
    .unwrap_err()
    .into_graph_failure();
    assert_failure(
        failure,
        "construct_graph",
        "cloned binding owner application must resolve",
        "missing",
        Provenance::new("cloned".into(), "store-0".into(), "construct_graph".into()),
    );

    let wrong_parameter = ParameterBinding::cloned(
        ParameterBindingIdentity::new("cloned".into()),
        ApplicationIdentity::new("application".into()),
        ParameterIdentity::new("missing-parameter".into()),
        ParameterStoreRevision::new("store-0".into()),
        ParameterBindingIdentity::new("shared".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let failure = construct_graph(GraphDeclaration::new(
        GraphRevision::new("graph".into()),
        vec![complete_function()],
        vec![complete_application()],
        base_graph().into_parts().3,
        vec![shared, wrong_parameter],
    ))
    .unwrap_err()
    .into_graph_failure();
    assert_failure(
        failure,
        "construct_graph",
        "cloned binding parameter must belong to owner application function",
        "missing-parameter",
        Provenance::new("cloned".into(), "store-0".into(), "construct_graph".into()),
    );
}

#[test]
fn complete_graph_rejects_unreferenced_shared_binding() {
    let shared = ParameterBinding::shared(
        ParameterBindingIdentity::new("shared".into()),
        FunctionIdentity::new("function".into()),
        ParameterIdentity::new("parameter-a".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let failure = construct_graph(GraphDeclaration::new(
        GraphRevision::new("graph".into()),
        vec![complete_function()],
        vec![],
        base_graph().into_parts().3,
        vec![shared],
    ))
    .unwrap_err()
    .into_graph_failure();
    assert_failure(
        failure,
        "construct_graph",
        "shared binding must have one or more application references",
        "shared",
        Provenance::new("shared".into(), "store-0".into(), "construct_graph".into()),
    );
}

#[test]
fn complete_graph_rejects_unreferenced_cloned_binding() {
    let graph = complete_graph();
    let (revision, functions, applications, sources, mut bindings) = graph.into_parts();
    bindings.push(ParameterBinding::cloned(
        ParameterBindingIdentity::new("cloned-extra".into()),
        ApplicationIdentity::new("application".into()),
        ParameterIdentity::new("parameter-b".into()),
        ParameterStoreRevision::new("store-0".into()),
        ParameterBindingIdentity::new("shared".into()),
        ParameterStoreRevision::new("store-0".into()),
    ));
    let failure = construct_graph(GraphDeclaration::new(
        revision.clone(),
        functions.clone(),
        applications.clone(),
        sources.clone(),
        bindings,
    ))
    .unwrap_err()
    .into_graph_failure();
    assert_failure(
        failure,
        "construct_graph",
        "cloned binding must be referenced by owner application parameter assignment",
        "cloned-extra",
        Provenance::new(
            "cloned-extra".into(),
            "store-0".into(),
            "construct_graph".into(),
        ),
    );
}

#[test]
fn non_owner_application_cloned_reference_is_owner_parameter_mismatch() {
    let graph = complete_graph();
    let (revision, functions, applications, sources, bindings) = graph.into_parts();
    let second_application = Application::new(
        ApplicationIdentity::new("application-2".into()),
        complete_function().function_revision().clone(),
        vec![
            Connection::new(
                ProductIdentity::new("source-a".into()),
                RequirementIdentity::new("argument-a".into()),
            ),
            Connection::new(
                ProductIdentity::new("source-b".into()),
                RequirementIdentity::new("argument-b".into()),
            ),
        ],
        vec![
            (
                ParameterIdentity::new("parameter-a".into()),
                ParameterBindingIdentity::new("shared".into()),
            ),
            (
                ParameterIdentity::new("parameter-b".into()),
                ParameterBindingIdentity::new("cloned".into()),
            ),
        ],
        Product::application_result(
            ProductIdentity::new("application-2-result".into()),
            ApplicationIdentity::new("application-2".into()),
            "number".into(),
            provenance("application-2-result"),
        ),
        provenance("application-2"),
    );
    let mut applications = applications;
    applications.push(second_application);
    let failure = construct_graph(GraphDeclaration::new(
        revision,
        functions,
        applications,
        sources,
        bindings,
    ))
    .unwrap_err()
    .into_graph_failure();
    assert_failure(
        failure,
        "construct_graph",
        "binding parameter and owner must match assignment",
        "cloned",
        provenance("application-2"),
    );
}

#[test]
fn transitional_graph_rejects_ambiguous_unresolved_binding_references() {
    let ambiguous = Application::new(
        ApplicationIdentity::new("application".into()),
        complete_function().function_revision().clone(),
        complete_application().argument_connections().to_vec(),
        vec![
            (
                ParameterIdentity::new("parameter-a".into()),
                ParameterBindingIdentity::new("future".into()),
            ),
            (
                ParameterIdentity::new("parameter-b".into()),
                ParameterBindingIdentity::new("future".into()),
            ),
        ],
        complete_application().result_product().clone(),
        provenance("application"),
    );
    let failure = apply_function(
        base_graph(),
        ApplicationDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-1".into()),
            ambiguous,
        ),
    )
    .unwrap_err()
    .into_graph_failure();
    assert_failure(
        failure,
        "apply_function",
        "unresolved binding references must have one future shared or cloned owner and parameter",
        "future",
        provenance("application"),
    );
}

#[test]
fn application_dependency_cycle_is_rejected() {
    let shared_a = ParameterBinding::shared(
        ParameterBindingIdentity::new("shared-a".into()),
        FunctionIdentity::new("function".into()),
        ParameterIdentity::new("parameter-a".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let shared_b = ParameterBinding::shared(
        ParameterBindingIdentity::new("shared-b".into()),
        FunctionIdentity::new("function".into()),
        ParameterIdentity::new("parameter-b".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let application_a = Application::new(
        ApplicationIdentity::new("application-a".into()),
        complete_function().function_revision().clone(),
        vec![
            Connection::new(
                ProductIdentity::new("result-b".into()),
                RequirementIdentity::new("argument-a".into()),
            ),
            Connection::new(
                ProductIdentity::new("source-b".into()),
                RequirementIdentity::new("argument-b".into()),
            ),
        ],
        vec![
            (
                ParameterIdentity::new("parameter-a".into()),
                ParameterBindingIdentity::new("shared-a".into()),
            ),
            (
                ParameterIdentity::new("parameter-b".into()),
                ParameterBindingIdentity::new("shared-b".into()),
            ),
        ],
        Product::application_result(
            ProductIdentity::new("result-a".into()),
            ApplicationIdentity::new("application-a".into()),
            "number".into(),
            provenance("result-a"),
        ),
        provenance("application-a"),
    );
    let application_b = Application::new(
        ApplicationIdentity::new("application-b".into()),
        complete_function().function_revision().clone(),
        vec![
            Connection::new(
                ProductIdentity::new("result-a".into()),
                RequirementIdentity::new("argument-a".into()),
            ),
            Connection::new(
                ProductIdentity::new("source-b".into()),
                RequirementIdentity::new("argument-b".into()),
            ),
        ],
        vec![
            (
                ParameterIdentity::new("parameter-a".into()),
                ParameterBindingIdentity::new("shared-a".into()),
            ),
            (
                ParameterIdentity::new("parameter-b".into()),
                ParameterBindingIdentity::new("shared-b".into()),
            ),
        ],
        Product::application_result(
            ProductIdentity::new("result-b".into()),
            ApplicationIdentity::new("application-b".into()),
            "number".into(),
            provenance("result-b"),
        ),
        provenance("application-b"),
    );
    let failure = construct_graph(GraphDeclaration::new(
        GraphRevision::new("graph".into()),
        vec![complete_function()],
        vec![application_b, application_a],
        base_graph().into_parts().3,
        vec![shared_b, shared_a],
    ))
    .unwrap_err()
    .into_graph_failure();
    assert_failure(
        failure,
        "construct_graph",
        "application dependency must be acyclic",
        "application-a",
        provenance("application-a"),
    );
}

#[test]
fn bind_parameter_rejects_existing_input_structure_violation_before_success_value() {
    let invalid = GraphDeclaration::new(
        GraphRevision::new("graph-0".into()),
        vec![complete_function()],
        vec![],
        vec![Product::application_result(
            ProductIdentity::new("misplaced".into()),
            ApplicationIdentity::new("application".into()),
            "number".into(),
            provenance("misplaced"),
        )],
        vec![],
    );
    let failure = bind_parameter(
        invalid,
        ParameterBindingDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-1".into()),
            ParameterBinding::shared(
                ParameterBindingIdentity::new("shared".into()),
                FunctionIdentity::new("function".into()),
                ParameterIdentity::new("parameter-a".into()),
                ParameterStoreRevision::new("store-0".into()),
            ),
        ),
    )
    .unwrap_err()
    .into_graph_failure();
    assert_failure(
        failure,
        "bind_parameter",
        "source product collection may contain source products only",
        "misplaced",
        provenance("misplaced"),
    );
}

#[test]
fn bind_parameter_uses_only_current_input_state_and_preserves_collections() {
    let first = bind_parameter(
        base_graph(),
        ParameterBindingDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-1".into()),
            ParameterBinding::shared(
                ParameterBindingIdentity::new("shared".into()),
                FunctionIdentity::new("function".into()),
                ParameterIdentity::new("parameter-a".into()),
                ParameterStoreRevision::new("store-0".into()),
            ),
        ),
    )
    .unwrap();
    let (revision, functions, applications, mut sources, bindings) = base_graph().into_parts();
    sources.push(Product::source(
        ProductIdentity::new("source-c".into()),
        "number".into(),
        provenance("source-c"),
    ));
    let second = bind_parameter(
        GraphDeclaration::new(revision, functions, applications, sources, bindings),
        ParameterBindingDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-1".into()),
            ParameterBinding::shared(
                ParameterBindingIdentity::new("shared".into()),
                FunctionIdentity::new("function".into()),
                ParameterIdentity::new("parameter-a".into()),
                ParameterStoreRevision::new("store-0".into()),
            ),
        ),
    )
    .unwrap();
    assert_eq!(first.source_products().len(), 2);
    assert_eq!(second.source_products().len(), 3);
    assert_eq!(second.parameter_bindings().len(), 1);
    assert!(second
        .source_products()
        .iter()
        .any(|product| product.identity().as_str() == "source-c"));
}

#[test]
fn first_failure_follows_validation_order_and_canonical_identity_order() {
    let mut duplicate_functions = vec![complete_function()];
    duplicate_functions.push(complete_function());
    let wrong_application_owner = Application::new(
        ApplicationIdentity::new("application".into()),
        complete_function().function_revision().clone(),
        vec![],
        vec![],
        Product::application_result(
            ProductIdentity::new("application-result".into()),
            ApplicationIdentity::new("other".into()),
            "number".into(),
            provenance("application-result"),
        ),
        provenance("application"),
    );
    assert_graph_failure(
        GraphDeclaration::new(
            GraphRevision::new("graph".into()),
            duplicate_functions,
            vec![wrong_application_owner],
            base_graph().into_parts().3,
            vec![],
        ),
        "function identity must be unique",
        "function",
    );

    let application = |identity: &str, owner: &str| {
        Application::new(
            ApplicationIdentity::new(identity.into()),
            complete_function().function_revision().clone(),
            vec![],
            vec![],
            Product::application_result(
                ProductIdentity::new(format!("{identity}-result")),
                ApplicationIdentity::new(owner.into()),
                "number".into(),
                provenance(&format!("{identity}-result")),
            ),
            provenance(identity),
        )
    };
    assert_graph_failure(
        GraphDeclaration::new(
            GraphRevision::new("graph".into()),
            vec![complete_function()],
            vec![
                application("application-b", "other"),
                application("application-a", "other"),
            ],
            base_graph().into_parts().3,
            vec![],
        ),
        "application result product owner must equal containing application identity",
        "application-a",
    );

    let (_, functions, applications, sources, bindings) = complete_graph().into_parts();
    let cloned_before_origin = ParameterBinding::cloned(
        ParameterBindingIdentity::new("cloned".into()),
        ApplicationIdentity::new("application".into()),
        ParameterIdentity::new("parameter-a".into()),
        ParameterStoreRevision::new("store-0".into()),
        ParameterBindingIdentity::new("missing-origin".into()),
        ParameterStoreRevision::new("missing-revision".into()),
    );
    let failure = construct_graph(GraphDeclaration::new(
        GraphRevision::new("graph".into()),
        functions,
        applications,
        sources,
        bindings
            .into_iter()
            .map(|binding| {
                if binding.identity().as_str() == "cloned" {
                    cloned_before_origin.clone()
                } else {
                    binding
                }
            })
            .collect(),
    ))
    .unwrap_err()
    .into_graph_failure();
    assert_failure(
        failure,
        "construct_graph",
        "binding parameter and owner must match assignment",
        "cloned",
        provenance("application"),
    );
}

#[test]
fn function_resolution_precedes_parameter_validation_across_all_applications() {
    let shared_a = ParameterBinding::shared(
        ParameterBindingIdentity::new("shared-a".into()),
        FunctionIdentity::new("function".into()),
        ParameterIdentity::new("parameter-a".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let shared_b = ParameterBinding::shared(
        ParameterBindingIdentity::new("shared-b".into()),
        FunctionIdentity::new("function".into()),
        ParameterIdentity::new("parameter-b".into()),
        ParameterStoreRevision::new("store-0".into()),
    );
    let application_a = Application::new(
        ApplicationIdentity::new("application-a".into()),
        complete_function().function_revision().clone(),
        complete_application().argument_connections().to_vec(),
        vec![(
            ParameterIdentity::new("parameter-a".into()),
            ParameterBindingIdentity::new("shared-a".into()),
        )],
        Product::application_result(
            ProductIdentity::new("application-a-result".into()),
            ApplicationIdentity::new("application-a".into()),
            "number".into(),
            provenance("application-a-result"),
        ),
        provenance("application-a"),
    );
    let application_z = Application::new(
        ApplicationIdentity::new("application-z".into()),
        QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
            FunctionIdentity::new("missing".into()),
            GraphRevision::new("function-revision".into()),
        ),
        vec![],
        vec![],
        Product::application_result(
            ProductIdentity::new("application-z-result".into()),
            ApplicationIdentity::new("application-z".into()),
            "number".into(),
            provenance("application-z-result"),
        ),
        provenance("application-z"),
    );
    let graph = |applications| {
        GraphDeclaration::new(
            GraphRevision::new("graph".into()),
            vec![complete_function()],
            applications,
            base_graph().into_parts().3,
            vec![shared_a.clone(), shared_b.clone()],
        )
    };
    let first = construct_graph(graph(vec![application_a.clone(), application_z.clone()]))
        .unwrap_err()
        .into_graph_failure();
    let second = construct_graph(graph(vec![application_z, application_a]))
        .unwrap_err()
        .into_graph_failure();
    assert_eq!(first, second);
    assert_failure(
        first,
        "construct_graph",
        "application function identity must resolve",
        "missing",
        provenance("application-z"),
    );
}

#[test]
fn function_result_producer_rejection_precedes_application_function_resolution() {
    let (revision, functions, applications, sources, bindings) =
        multiple_function_graph().into_parts();
    let original_a = applications[0].clone();
    let application_a = Application::new(
        original_a.identity().clone(),
        original_a.function_revision().clone(),
        vec![
            Connection::new(
                ProductIdentity::new("function-z-result".into()),
                RequirementIdentity::new("function-a-argument-a".into()),
            ),
            original_a.argument_connections()[1].clone(),
        ],
        original_a.parameter_assignments().to_vec(),
        original_a.result_product().clone(),
        original_a.provenance().clone(),
    );
    let application_z = Application::new(
        ApplicationIdentity::new("application-z".into()),
        QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
            FunctionIdentity::new("missing".into()),
            GraphRevision::new("function-revision".into()),
        ),
        vec![],
        vec![],
        Product::application_result(
            ProductIdentity::new("application-z-result".into()),
            ApplicationIdentity::new("application-z".into()),
            "number".into(),
            provenance("application-z-result"),
        ),
        provenance("application-z"),
    );
    let graph = |applications: Vec<Application>| {
        GraphDeclaration::new(
            revision.clone(),
            functions.clone(),
            applications,
            sources.clone(),
            bindings.clone(),
        )
    };
    assert_graph_failure(
        graph(vec![application_a.clone(), application_z.clone()]),
        "function result product must not be an argument connection producer",
        "function-z-result",
    );
    assert_graph_failure(
        graph(vec![application_z, application_a]),
        "function result product must not be an argument connection producer",
        "function-z-result",
    );
}

#[test]
fn duplicate_failure_payload_is_stable_for_permuted_invalid_collections() {
    let graph = complete_graph();
    let (revision, functions, applications, sources, bindings) = graph.into_parts();
    let cases = [
        (
            GraphDeclaration::new(
                revision.clone(),
                functions.clone(),
                vec![applications[0].clone(), applications[0].clone()],
                sources.clone(),
                bindings.clone(),
            ),
            GraphDeclaration::new(
                revision.clone(),
                functions.clone(),
                vec![applications[0].clone(), applications[0].clone()],
                sources.clone(),
                bindings.clone(),
            ),
        ),
        (
            GraphDeclaration::new(
                revision.clone(),
                functions.clone(),
                applications.clone(),
                vec![sources[1].clone(), sources[0].clone(), sources[0].clone()],
                bindings.clone(),
            ),
            GraphDeclaration::new(
                revision.clone(),
                functions.clone(),
                applications.clone(),
                vec![sources[0].clone(), sources[1].clone(), sources[0].clone()],
                bindings.clone(),
            ),
        ),
        (
            GraphDeclaration::new(
                revision.clone(),
                vec![FunctionDefinition::primitive(
                    complete_function().function_revision().clone(),
                    vec![
                        complete_function().argument_requirements()[1].clone(),
                        complete_function().argument_requirements()[0].clone(),
                        complete_function().argument_requirements()[0].clone(),
                    ],
                    complete_function().parameter_requirements().to_vec(),
                    complete_function().result_product().clone(),
                    "primitive".into(),
                    provenance("function"),
                )],
                vec![],
                sources.clone(),
                vec![],
            ),
            GraphDeclaration::new(
                revision.clone(),
                vec![FunctionDefinition::primitive(
                    complete_function().function_revision().clone(),
                    vec![
                        complete_function().argument_requirements()[0].clone(),
                        complete_function().argument_requirements()[1].clone(),
                        complete_function().argument_requirements()[0].clone(),
                    ],
                    complete_function().parameter_requirements().to_vec(),
                    complete_function().result_product().clone(),
                    "primitive".into(),
                    provenance("function"),
                )],
                vec![],
                sources.clone(),
                vec![],
            ),
        ),
        (
            GraphDeclaration::new(
                revision.clone(),
                vec![FunctionDefinition::primitive(
                    complete_function().function_revision().clone(),
                    complete_function().argument_requirements().to_vec(),
                    vec![
                        ParameterIdentity::new("parameter-b".into()),
                        ParameterIdentity::new("parameter-a".into()),
                        ParameterIdentity::new("parameter-a".into()),
                    ],
                    complete_function().result_product().clone(),
                    "primitive".into(),
                    provenance("function"),
                )],
                vec![],
                sources.clone(),
                vec![],
            ),
            GraphDeclaration::new(
                revision.clone(),
                vec![FunctionDefinition::primitive(
                    complete_function().function_revision().clone(),
                    complete_function().argument_requirements().to_vec(),
                    vec![
                        ParameterIdentity::new("parameter-a".into()),
                        ParameterIdentity::new("parameter-b".into()),
                        ParameterIdentity::new("parameter-a".into()),
                    ],
                    complete_function().result_product().clone(),
                    "primitive".into(),
                    provenance("function"),
                )],
                vec![],
                sources.clone(),
                vec![],
            ),
        ),
        (
            GraphDeclaration::new(
                revision.clone(),
                functions.clone(),
                applications.clone(),
                sources.clone(),
                vec![
                    bindings[1].clone(),
                    bindings[0].clone(),
                    bindings[0].clone(),
                ],
            ),
            GraphDeclaration::new(
                revision,
                functions,
                applications,
                sources,
                vec![
                    bindings[0].clone(),
                    bindings[1].clone(),
                    bindings[0].clone(),
                ],
            ),
        ),
    ];
    for (first, second) in cases {
        let first = construct_graph(first).unwrap_err().into_graph_failure();
        let second = construct_graph(second).unwrap_err().into_graph_failure();
        assert_eq!(first, second);
        assert!(first.contributing_failures().is_empty());
    }
}

#[test]
fn construct_graph_accepts_multiple_function_definitions_with_distinct_applications() {
    let graph = multiple_function_graph();
    let (revision, functions, mut applications, sources, mut bindings) = graph.clone().into_parts();
    applications.push(function_z_application());
    bindings.push(ParameterBinding::shared(
        ParameterBindingIdentity::new("shared-z".into()),
        FunctionIdentity::new("function-z".into()),
        ParameterIdentity::new("function-z-parameter-a".into()),
        ParameterStoreRevision::new("store-z".into()),
    ));
    bindings.push(ParameterBinding::cloned(
        ParameterBindingIdentity::new("cloned-z".into()),
        ApplicationIdentity::new("application-z".into()),
        ParameterIdentity::new("function-z-parameter-b".into()),
        ParameterStoreRevision::new("store-z".into()),
        ParameterBindingIdentity::new("shared-z".into()),
        ParameterStoreRevision::new("store-z".into()),
    ));
    let graph = GraphDeclaration::new(revision, functions, applications, sources, bindings);
    assert_eq!(construct_graph(graph.clone()), Ok(graph.clone()));
    assert_eq!(graph.function_definitions().len(), 2);
    assert_eq!(
        graph
            .function_definitions()
            .iter()
            .map(|function| function.function_revision().identity().as_str())
            .collect::<Vec<_>>(),
        vec!["function-a", "function-z"]
    );
    assert_eq!(graph.applications().len(), 2);
}

#[test]
fn apply_function_preserves_every_existing_declaration_and_adds_only_the_application() {
    let input = multiple_function_graph();
    let application = function_z_application();
    let result = apply_function(
        input.clone(),
        ApplicationDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-1".into()),
            application.clone(),
        ),
    )
    .unwrap();
    assert_eq!(result.revision(), &GraphRevision::new("graph-1".into()));
    assert_eq!(result.function_definitions(), input.function_definitions());
    assert_eq!(result.source_products(), input.source_products());
    assert_eq!(result.parameter_bindings(), input.parameter_bindings());
    let mut expected_applications = input.applications().to_vec();
    expected_applications.push(application);
    let expected = GraphDeclaration::new(
        GraphRevision::new("graph-1".into()),
        input.function_definitions().to_vec(),
        expected_applications,
        input.source_products().to_vec(),
        input.parameter_bindings().to_vec(),
    );
    assert_eq!(result.applications(), expected.applications());
}

#[test]
fn bind_parameter_preserves_every_existing_declaration_and_adds_only_the_binding() {
    let input = multiple_function_graph();
    let binding = ParameterBinding::shared(
        ParameterBindingIdentity::new("shared-z".into()),
        FunctionIdentity::new("function-z".into()),
        ParameterIdentity::new("function-z-parameter-a".into()),
        ParameterStoreRevision::new("store-z".into()),
    );
    let result = bind_parameter(
        input.clone(),
        ParameterBindingDeclaration::new(
            GraphRevision::new("graph-0".into()),
            GraphRevision::new("graph-1".into()),
            binding.clone(),
        ),
    )
    .unwrap();
    assert_eq!(result.revision(), &GraphRevision::new("graph-1".into()));
    assert_eq!(result.function_definitions(), input.function_definitions());
    assert_eq!(result.applications(), input.applications());
    assert_eq!(result.source_products(), input.source_products());
    let mut expected_bindings = input.parameter_bindings().to_vec();
    expected_bindings.push(binding);
    let expected = GraphDeclaration::new(
        GraphRevision::new("graph-1".into()),
        input.function_definitions().to_vec(),
        input.applications().to_vec(),
        input.source_products().to_vec(),
        expected_bindings,
    );
    assert_eq!(result.parameter_bindings(), expected.parameter_bindings());
}
