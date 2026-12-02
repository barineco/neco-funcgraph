use std::collections::BTreeMap;

use neco_funcgraph::{
    construct_graph, Application, ApplicationIdentity, Connection, FunctionDefinition,
    FunctionIdentity, GraphDeclaration, GraphFailure, GraphRevision, Product, ProductIdentity,
    Provenance, QualifiedRevision, Requirement, RequirementIdentity,
};

const CONDITION: &str = "application dependency must be acyclic";

fn provenance(identity: &str, derivation: &str) -> Provenance {
    Provenance::new(identity.into(), "revision".into(), derivation.into())
}

fn application_identity(label: usize) -> String {
    format!("app-{label:02}")
}

fn result_identity(label: usize) -> String {
    format!("result-{label:02}")
}

fn source_identity(position: usize) -> String {
    format!("source-{position:02}")
}

fn argument_identity(position: usize) -> String {
    format!("argument-{position:02}")
}

fn function(size: usize) -> FunctionDefinition {
    let identity = FunctionIdentity::new("function".into());
    let arguments = (0..size)
        .map(|position| {
            Requirement::new(
                RequirementIdentity::new(argument_identity(position)),
                identity.clone(),
                "number".into(),
                provenance(&argument_identity(position), "argument"),
            )
        })
        .collect();
    FunctionDefinition::primitive(
        QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
            identity.clone(),
            GraphRevision::new("function-revision".into()),
        ),
        arguments,
        Vec::new(),
        Product::function_result(
            ProductIdentity::new("function-result".into()),
            identity,
            "number".into(),
            provenance("function-result", "functionResult"),
        ),
        "test-primitive".into(),
        provenance("function", "primitive"),
    )
}

fn build(adjacency: &[Vec<bool>], labels: &[usize]) -> GraphDeclaration {
    let size = labels.len();
    let definition = function(size);
    let applications = labels
        .iter()
        .enumerate()
        .map(|(node, label)| {
            let identity = application_identity(*label);
            let connections = (0..size)
                .map(|producer| {
                    let product = if adjacency[node][producer] {
                        result_identity(labels[producer])
                    } else {
                        source_identity(producer)
                    };
                    Connection::new(
                        ProductIdentity::new(product),
                        RequirementIdentity::new(argument_identity(producer)),
                    )
                })
                .collect();
            Application::new(
                ApplicationIdentity::new(identity.clone()),
                definition.function_revision().clone(),
                connections,
                Vec::new(),
                Product::application_result(
                    ProductIdentity::new(result_identity(*label)),
                    ApplicationIdentity::new(identity.clone()),
                    "number".into(),
                    provenance(&result_identity(*label), "applicationResult"),
                ),
                provenance(&identity, "application"),
            )
        })
        .collect();
    let sources = (0..size)
        .map(|position| {
            Product::source(
                ProductIdentity::new(source_identity(position)),
                "number".into(),
                provenance(&source_identity(position), "source"),
            )
        })
        .collect();
    GraphDeclaration::new(
        GraphRevision::new(format!("graph-{size}")),
        vec![definition],
        applications,
        sources,
        Vec::new(),
    )
}

fn reachability(adjacency: &[Vec<bool>]) -> Vec<Vec<bool>> {
    let size = adjacency.len();
    let mut reach = adjacency.to_vec();
    for through in 0..size {
        for from in 0..size {
            for to in 0..size {
                if reach[from][through] && reach[through][to] {
                    reach[from][to] = true;
                }
            }
        }
    }
    reach
}

fn first_cyclic_identity(
    graph: &GraphDeclaration,
    adjacency: &[Vec<bool>],
    labels: &[usize],
) -> Option<String> {
    let reach = reachability(adjacency);
    let cyclic: BTreeMap<String, bool> = labels
        .iter()
        .enumerate()
        .map(|(node, label)| (application_identity(*label), reach[node][node]))
        .collect();
    graph
        .applications()
        .iter()
        .map(|application| application.identity().as_str())
        .find(|identity| cyclic.get(*identity).copied().unwrap_or(false))
        .map(str::to_owned)
}

fn assert_rejected(failure: GraphFailure, witness: &str) {
    assert_eq!(failure.failing_operation(), "construct_graph");
    assert_eq!(failure.violated_condition(), CONDITION);
    assert_eq!(failure.witness(), Some(witness));
    assert_eq!(
        failure.operand_provenance(),
        &provenance(witness, "application")
    );
    assert!(failure.contributing_failures().is_empty());
}

fn assert_matches_reference(adjacency: &[Vec<bool>], labels: &[usize]) {
    let graph = build(adjacency, labels);
    let identities: Vec<&str> = graph
        .applications()
        .iter()
        .map(|application| application.identity().as_str())
        .collect();
    assert!(
        identities.windows(2).all(|pair| pair[0] < pair[1]),
        "applications must follow identity order: {identities:?}"
    );
    let expected = first_cyclic_identity(&graph, adjacency, labels);
    match (construct_graph(graph.clone()), expected) {
        (Ok(validated), None) => assert_eq!(validated, graph),
        (Err(error), Some(witness)) => assert_rejected(error.into_graph_failure(), &witness),
        (result, expected) => panic!(
            "adjacency {adjacency:?} labels {labels:?}: result {result:?}, expected {expected:?}"
        ),
    }
}

fn assert_rejected_at(adjacency: &[Vec<bool>], labels: &[usize], witness: &str) {
    let error = construct_graph(build(adjacency, labels))
        .unwrap_err()
        .into_graph_failure();
    assert_rejected(error, witness);
}

fn assert_accepted(adjacency: &[Vec<bool>], labels: &[usize]) {
    let graph = build(adjacency, labels);
    assert_eq!(construct_graph(graph.clone()).unwrap(), graph);
}

fn permutations(items: &[usize]) -> Vec<Vec<usize>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut result = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let mut rest = items.to_vec();
        rest.remove(index);
        for mut tail in permutations(&rest) {
            tail.insert(0, *item);
            result.push(tail);
        }
    }
    result
}

fn matrix(size: usize, bits: u32) -> Vec<Vec<bool>> {
    (0..size)
        .map(|row| {
            (0..size)
                .map(|column| ((bits >> (row * size + column)) & 1) == 1)
                .collect()
        })
        .collect()
}

#[test]
fn cycle_witness_matches_transitive_closure_for_every_graph_up_to_three_applications() {
    let mut checked = 0;
    for size in 0..=3 {
        let orders = permutations(&(0..size).collect::<Vec<_>>());
        for bits in 0..(1_u32 << (size * size)) {
            let adjacency = matrix(size, bits);
            for labels in &orders {
                assert_matches_reference(&adjacency, labels);
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 3107);
}

#[test]
fn self_loop_on_the_only_application_is_the_cycle_witness() {
    assert_rejected_at(&[vec![true]], &[0], "app-00");
}

#[test]
fn self_loop_keeps_its_application_position_after_an_acyclic_application() {
    let adjacency = vec![vec![true, false], vec![true, false]];
    assert_rejected_at(&adjacency, &[1, 0], "app-01");
}

#[test]
fn non_cyclic_upstream_listed_first_is_not_the_witness() {
    let adjacency = vec![
        vec![false, false, false],
        vec![true, false, true],
        vec![false, true, false],
    ];
    assert_rejected_at(&adjacency, &[0, 1, 2], "app-01");
}

#[test]
fn first_cycle_member_in_application_order_is_chosen_across_disjoint_cycles() {
    let adjacency = vec![
        vec![false, true, false, false],
        vec![true, false, false, false],
        vec![false, false, false, true],
        vec![false, false, true, false],
    ];
    assert_rejected_at(&adjacency, &[2, 3, 0, 1], "app-00");
}

#[test]
fn acyclic_chain_is_accepted_in_identity_order() {
    let adjacency = vec![
        vec![false, false, false],
        vec![true, false, false],
        vec![false, true, false],
    ];
    assert_accepted(&adjacency, &[0, 1, 2]);
}
