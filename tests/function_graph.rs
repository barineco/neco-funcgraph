use neco_funcgraph::{
    Application, ApplicationIdentity, Connection, FunctionDefinition, FunctionIdentity,
    GraphDeclaration, GraphRevision, ParameterBindingIdentity, ParameterIdentity, Product,
    ProductIdentity, Provenance, QualifiedRevision, Requirement, RequirementIdentity,
};

fn provenance(label: &str) -> Provenance {
    Provenance::new(label.into(), "revision".into(), "test".into())
}

#[test]
fn declarations_preserve_values_and_normalize_collections() {
    let function = FunctionDefinition::body(
        QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
            FunctionIdentity::new("function".into()),
            GraphRevision::new("f".into()),
        ),
        vec![
            Requirement::new(
                RequirementIdentity::new("b".into()),
                FunctionIdentity::new("function".into()),
                "domain".into(),
                provenance("b"),
            ),
            Requirement::new(
                RequirementIdentity::new("a".into()),
                FunctionIdentity::new("function".into()),
                "domain".into(),
                provenance("a"),
            ),
        ],
        vec![
            ParameterIdentity::new("z".into()),
            ParameterIdentity::new("a".into()),
        ],
        Product::function_result(
            ProductIdentity::new("result".into()),
            FunctionIdentity::new("function".into()),
            "result-domain".into(),
            provenance("result"),
        ),
        " body\nidentity ".into(),
        provenance("function"),
    );
    assert_eq!(function.argument_requirements()[0].identity().as_str(), "a");
    assert_eq!(function.parameter_requirements()[0].as_str(), "a");
    assert_eq!(function.body_identity(), Some(" body\nidentity "));
    assert_eq!(function.primitive_identity(), None);

    let application = Application::new(
        ApplicationIdentity::new("application".into()),
        function.function_revision().clone(),
        vec![
            Connection::new(
                ProductIdentity::new("source-b".into()),
                RequirementIdentity::new("b".into()),
            ),
            Connection::new(
                ProductIdentity::new("source-a".into()),
                RequirementIdentity::new("a".into()),
            ),
        ],
        vec![
            (
                ParameterIdentity::new("z".into()),
                ParameterBindingIdentity::new("binding-z".into()),
            ),
            (
                ParameterIdentity::new("a".into()),
                ParameterBindingIdentity::new("binding-a".into()),
            ),
        ],
        Product::application_result(
            ProductIdentity::new("application-result".into()),
            ApplicationIdentity::new("application".into()),
            "result-domain".into(),
            provenance("application-result"),
        ),
        provenance("application"),
    );
    assert_eq!(
        application.argument_connections()[0]
            .consumer_requirement_identity()
            .as_str(),
        "a"
    );
    assert_eq!(application.parameter_assignments()[0].0.as_str(), "a");

    let graph = GraphDeclaration::new(
        GraphRevision::new("graph".into()),
        vec![function],
        vec![application],
        vec![
            Product::source(
                ProductIdentity::new("source-b".into()),
                "domain".into(),
                provenance("source-b"),
            ),
            Product::source(
                ProductIdentity::new("source-a".into()),
                "domain".into(),
                provenance("source-a"),
            ),
        ],
        vec![],
    );
    assert_eq!(graph.source_products()[0].identity().as_str(), "source-a");
}

#[test]
fn product_variants_and_parts_preserve_opaque_text() {
    let source = Product::source(
        ProductIdentity::new("source".into()),
        " \nA\u{0301} \n".into(),
        provenance("source"),
    );
    assert!(source.is_source());
    assert!(!source.is_function_result());
    assert_eq!(source.domain(), " \nA\u{0301} \n");
    assert_eq!(source.owner_function_identity(), None);
    assert_eq!(source.owner_application_identity(), None);

    let function = Product::function_result(
        ProductIdentity::new("function-result".into()),
        FunctionIdentity::new("function".into()),
        "".into(),
        provenance("function-result"),
    );
    assert!(function.is_function_result());
    assert_eq!(
        function.owner_function_identity().unwrap().as_str(),
        "function"
    );
    assert_eq!(function.into_parts().3.unwrap().as_str(), "function");

    let application = Product::application_result(
        ProductIdentity::new("application-result".into()),
        ApplicationIdentity::new("application".into()),
        "  lower\nUPPER  ".into(),
        provenance("application-result"),
    );
    assert!(application.is_application_result());
    assert_eq!(
        application.owner_application_identity().unwrap().as_str(),
        "application"
    );
    let (_, domain, _, function_owner, application_owner) = application.into_parts();
    assert_eq!(domain, "  lower\nUPPER  ");
    assert_eq!(function_owner, None);
    assert_eq!(application_owner.unwrap().as_str(), "application");
}

#[test]
fn constructors_keep_duplicates_while_normalizing_nested_collections() {
    let function = FunctionDefinition::body(
        QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
            FunctionIdentity::new("f".into()),
            GraphRevision::new("f-r".into()),
        ),
        vec![
            Requirement::new(
                RequirementIdentity::new("b".into()),
                FunctionIdentity::new("f".into()),
                "d".into(),
                provenance("b"),
            ),
            Requirement::new(
                RequirementIdentity::new("a".into()),
                FunctionIdentity::new("f".into()),
                "d".into(),
                provenance("a-1"),
            ),
            Requirement::new(
                RequirementIdentity::new("a".into()),
                FunctionIdentity::new("f".into()),
                "d".into(),
                provenance("a-2"),
            ),
        ],
        vec![
            ParameterIdentity::new("z".into()),
            ParameterIdentity::new("z".into()),
        ],
        Product::function_result(
            ProductIdentity::new("r".into()),
            FunctionIdentity::new("f".into()),
            "result".into(),
            provenance("r"),
        ),
        " primitive-looking body ".into(),
        provenance("f"),
    );
    assert_eq!(
        function
            .argument_requirements()
            .iter()
            .map(|requirement| requirement.identity().as_str())
            .collect::<Vec<_>>(),
        vec!["a", "a", "b"]
    );
    assert_eq!(function.parameter_requirements().len(), 2);
    assert!(function.is_body());
    assert_eq!(function.body_identity(), Some(" primitive-looking body "));
    assert_eq!(function.primitive_identity(), None);
}
