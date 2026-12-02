use alloc::{collections::BTreeMap, format, string::String, vec::Vec};

use crate::failure::mismatch_witness;
use crate::{
    Application, ApplicationDeclaration, ApplicationFailure, FunctionDefinition,
    GraphConstructionFailure, GraphDeclaration, GraphFailure, ParameterBinding,
    ParameterBindingDeclaration, ParameterBindingFailure, Product, Provenance,
};

enum ValidationMode {
    Complete,
    Transitional,
}

pub fn construct_graph(
    graph: GraphDeclaration,
) -> Result<GraphDeclaration, GraphConstructionFailure> {
    validate(&graph, ValidationMode::Complete, "construct_graph")
        .map_err(GraphConstructionFailure::new)?;
    Ok(graph)
}

pub fn apply_function(
    graph: GraphDeclaration,
    declaration: ApplicationDeclaration,
) -> Result<GraphDeclaration, ApplicationFailure> {
    if graph.revision() != declaration.source_graph_revision() {
        let witness = mismatch_witness(
            declaration.source_graph_revision().as_str(),
            graph.revision().as_str(),
        );
        return Err(ApplicationFailure::new(failure(
            "apply_function",
            declaration.application().provenance(),
            "input graph revision must equal request source revision",
            Some(witness.as_str()),
        )));
    }
    if declaration.source_graph_revision() == declaration.result_graph_revision() {
        return Err(ApplicationFailure::new(failure(
            "apply_function",
            declaration.application().provenance(),
            "result graph revision must differ from source revision",
            Some(declaration.result_graph_revision().as_str()),
        )));
    }
    let (_, functions, mut applications, products, bindings) = graph.into_parts();
    applications.push(declaration.application().clone());
    let result = GraphDeclaration::new(
        declaration.result_graph_revision().clone(),
        functions,
        applications,
        products,
        bindings,
    );
    validate_partial_graph(&result, "apply_function").map_err(ApplicationFailure::new)?;
    Ok(result)
}

pub fn bind_parameter(
    graph: GraphDeclaration,
    declaration: ParameterBindingDeclaration,
) -> Result<GraphDeclaration, ParameterBindingFailure> {
    if graph.revision() != declaration.source_graph_revision() {
        let witness = mismatch_witness(
            declaration.source_graph_revision().as_str(),
            graph.revision().as_str(),
        );
        return Err(ParameterBindingFailure::new(failure(
            "bind_parameter",
            &binding_provenance(declaration.binding(), "bind_parameter"),
            "input graph revision must equal request source revision",
            Some(witness.as_str()),
        )));
    }
    if declaration.source_graph_revision() == declaration.result_graph_revision() {
        return Err(ParameterBindingFailure::new(failure(
            "bind_parameter",
            &binding_provenance(declaration.binding(), "bind_parameter"),
            "result graph revision must differ from source revision",
            Some(declaration.result_graph_revision().as_str()),
        )));
    }
    let (_, functions, applications, products, mut bindings) = graph.into_parts();
    bindings.push(declaration.binding().clone());
    let result = GraphDeclaration::new(
        declaration.result_graph_revision().clone(),
        functions,
        applications,
        products,
        bindings,
    );
    validate_partial_graph(&result, "bind_parameter").map_err(ParameterBindingFailure::new)?;
    Ok(result)
}

pub(crate) fn validate_partial_graph(
    graph: &GraphDeclaration,
    operation: &str,
) -> Result<(), GraphFailure> {
    validate(graph, ValidationMode::Transitional, operation)
}

fn validate(
    graph: &GraphDeclaration,
    mode: ValidationMode,
    operation: &str,
) -> Result<(), GraphFailure> {
    duplicate(
        graph
            .function_definitions()
            .iter()
            .map(|value| value.function_revision().identity().as_str()),
        graph.revision(),
        operation,
        "function identity must be unique",
    )?;
    duplicate(
        graph
            .applications()
            .iter()
            .map(|value| value.identity().as_str()),
        graph.revision(),
        operation,
        "application identity must be unique",
    )?;
    duplicate(
        products(graph)
            .iter()
            .map(|value| value.identity().as_str()),
        graph.revision(),
        operation,
        "product identity must be unique",
    )?;
    duplicate(
        requirements(graph)
            .iter()
            .map(|value| value.identity().as_str()),
        graph.revision(),
        operation,
        "requirement identity must be unique",
    )?;
    duplicate(
        parameters(graph).iter().map(|value| value.as_str()),
        graph.revision(),
        operation,
        "parameter identity must be unique",
    )?;
    duplicate_bindings(graph, operation)?;

    for function in graph.function_definitions() {
        let identity = function.function_revision().identity();
        if function.result_product().owner_function_identity() != Some(identity) {
            return Err(failure(
                operation,
                function.result_product().provenance(),
                "function result product owner must equal containing function identity",
                Some(identity.as_str()),
            ));
        }
        for requirement in function.argument_requirements() {
            if requirement.owner_function_identity() != identity {
                return Err(failure(
                    operation,
                    requirement.provenance(),
                    "requirement owner must equal containing function identity",
                    Some(identity.as_str()),
                ));
            }
        }
    }
    for application in graph.applications() {
        if application.result_product().owner_application_identity() != Some(application.identity())
        {
            return Err(failure(
                operation,
                application.result_product().provenance(),
                "application result product owner must equal containing application identity",
                Some(application.identity().as_str()),
            ));
        }
    }
    for product in graph.source_products() {
        if !product.is_source() {
            return Err(failure(
                operation,
                product.provenance(),
                "source product collection may contain source products only",
                Some(product.identity().as_str()),
            ));
        }
    }

    for application in graph.applications() {
        validate_argument_producer_is_not_function_result(graph, application, operation)?;
    }
    for application in graph.applications() {
        validate_application_function(graph, application, operation)?;
    }
    for application in graph.applications() {
        validate_application_arguments(graph, application, operation)?;
    }
    for application in graph.applications() {
        validate_application_result_domain(graph, application, operation)?;
    }
    for application in graph.applications() {
        validate_application_parameters(graph, application, operation)?;
    }
    validate_bindings(graph, mode, operation)?;
    validate_cycles(graph, operation)
}

fn duplicate<'a, I>(
    values: I,
    graph_revision: &crate::GraphRevision,
    operation: &str,
    condition: &str,
) -> Result<(), GraphFailure>
where
    I: Iterator<Item = &'a str>,
{
    let mut values: Vec<&str> = values.collect();
    values.sort();
    if let Some(identity) = values
        .windows(2)
        .find_map(|pair| (pair[0] == pair[1]).then_some(pair[0]))
    {
        return Err(failure(
            operation,
            &duplicate_provenance(identity, graph_revision, operation),
            condition,
            Some(identity),
        ));
    }
    Ok(())
}

fn duplicate_bindings(graph: &GraphDeclaration, operation: &str) -> Result<(), GraphFailure> {
    let mut bindings: Vec<&ParameterBinding> = graph.parameter_bindings().iter().collect();
    bindings.sort_by(|left, right| left.identity().as_str().cmp(right.identity().as_str()));
    if let Some(binding) = bindings
        .windows(2)
        .find_map(|pair| (pair[0].identity() == pair[1].identity()).then_some(pair[0]))
    {
        return Err(failure(
            operation,
            &duplicate_provenance(binding.identity().as_str(), graph.revision(), operation),
            "parameter binding identity must be unique",
            Some(binding.identity().as_str()),
        ));
    }
    Ok(())
}

fn application_function<'a>(
    graph: &'a GraphDeclaration,
    application: &Application,
    operation: &str,
) -> Result<&'a FunctionDefinition, GraphFailure> {
    let function = graph
        .function_definitions()
        .iter()
        .find(|definition| {
            definition.function_revision().identity() == application.function_revision().identity()
        })
        .ok_or_else(|| {
            failure(
                operation,
                application.provenance(),
                "application function identity must resolve",
                Some(application.function_revision().identity().as_str()),
            )
        })?;
    if function.function_revision().revision() != application.function_revision().revision() {
        Err(failure(
            operation,
            application.provenance(),
            "application function revision must equal function definition revision",
            Some(application.function_revision().revision().as_str()),
        ))
    } else {
        Ok(function)
    }
}

fn validate_application_function(
    graph: &GraphDeclaration,
    application: &Application,
    operation: &str,
) -> Result<(), GraphFailure> {
    application_function(graph, application, operation).map(|_| ())
}

fn validate_argument_producer_is_not_function_result(
    graph: &GraphDeclaration,
    application: &Application,
    operation: &str,
) -> Result<(), GraphFailure> {
    for connection in application.argument_connections() {
        if graph.function_definitions().iter().any(|definition| {
            definition.result_product().identity() == connection.producer_product_identity()
        }) {
            return Err(failure(
                operation,
                application.provenance(),
                "function result product must not be an argument connection producer",
                Some(connection.producer_product_identity().as_str()),
            ));
        }
    }
    Ok(())
}

fn validate_application_arguments(
    graph: &GraphDeclaration,
    application: &Application,
    operation: &str,
) -> Result<(), GraphFailure> {
    let function = application_function(graph, application, operation)?;
    let requirements = function.argument_requirements();
    for connection in application.argument_connections() {
        let requirement = requirements
            .iter()
            .find(|value| value.identity() == connection.consumer_requirement_identity())
            .ok_or_else(|| {
                failure(
                    operation,
                    application.provenance(),
                    "argument connection must not reference an additional requirement",
                    Some(connection.consumer_requirement_identity().as_str()),
                )
            })?;
        let product = graph
            .source_products()
            .iter()
            .chain(graph.applications().iter().map(Application::result_product))
            .find(|value| value.identity() == connection.producer_product_identity())
            .ok_or_else(|| {
                failure(
                    operation,
                    application.provenance(),
                    "argument connection producer product must resolve",
                    Some(connection.producer_product_identity().as_str()),
                )
            })?;
        if product.domain() != requirement.domain() {
            return Err(failure(
                operation,
                application.provenance(),
                "argument connection producer and requirement domains must match",
                Some(connection.consumer_requirement_identity().as_str()),
            ));
        }
    }
    exact_once(
        application
            .argument_connections()
            .iter()
            .map(|value| value.consumer_requirement_identity().as_str()),
        requirements.iter().map(|value| value.identity().as_str()),
        application.provenance(),
        operation,
        "argument connection",
    )?;
    Ok(())
}

fn validate_application_result_domain(
    graph: &GraphDeclaration,
    application: &Application,
    operation: &str,
) -> Result<(), GraphFailure> {
    let function = application_function(graph, application, operation)?;
    if application.result_product().domain() != function.result_product().domain() {
        return Err(failure(
            operation,
            application.provenance(),
            "application result product domain must equal function result product domain",
            Some(application.identity().as_str()),
        ));
    }
    Ok(())
}

fn validate_application_parameters(
    graph: &GraphDeclaration,
    application: &Application,
    operation: &str,
) -> Result<(), GraphFailure> {
    let function = application_function(graph, application, operation)?;
    for (parameter, _) in application.parameter_assignments() {
        if !function
            .parameter_requirements()
            .iter()
            .any(|expected| expected == parameter)
        {
            return Err(failure(
                operation,
                application.provenance(),
                "parameter assignment must not reference an additional parameter",
                Some(parameter.as_str()),
            ));
        }
    }
    exact_once(
        application
            .parameter_assignments()
            .iter()
            .map(|value| value.0.as_str()),
        function
            .parameter_requirements()
            .iter()
            .map(|value| value.as_str()),
        application.provenance(),
        operation,
        "parameter assignment",
    )?;
    Ok(())
}

fn exact_once<'a, I, J>(
    actual: I,
    expected: J,
    provenance: &Provenance,
    operation: &str,
    noun: &str,
) -> Result<(), GraphFailure>
where
    I: Iterator<Item = &'a str>,
    J: Iterator<Item = &'a str>,
{
    let mut actual: Vec<&str> = actual.collect();
    let mut expected: Vec<&str> = expected.collect();
    actual.sort();
    expected.sort();
    for pair in actual.windows(2) {
        if pair[0] == pair[1] {
            return Err(failure(
                operation,
                provenance,
                &format!("{noun} must occur once"),
                Some(pair[0]),
            ));
        }
    }
    for item in &expected {
        if !actual.iter().any(|value| value == item) {
            return Err(failure(
                operation,
                provenance,
                &format!("{noun} is missing"),
                Some(item),
            ));
        }
    }
    Ok(())
}

fn validate_bindings(
    graph: &GraphDeclaration,
    mode: ValidationMode,
    operation: &str,
) -> Result<(), GraphFailure> {
    for binding in graph.parameter_bindings() {
        if let Some(function) = binding.owner_function_identity() {
            let definition = graph
                .function_definitions()
                .iter()
                .find(|value| value.function_revision().identity() == function)
                .ok_or_else(|| {
                    failure(
                        operation,
                        &binding_provenance(binding, operation),
                        "shared binding owner function must resolve",
                        Some(function.as_str()),
                    )
                })?;
            if !definition
                .parameter_requirements()
                .iter()
                .any(|parameter| parameter == binding.parameter_identity())
            {
                return Err(failure(
                    operation,
                    &binding_provenance(binding, operation),
                    "shared binding parameter must belong to owner function",
                    Some(binding.parameter_identity().as_str()),
                ));
            }
        }
        if let Some(application) = binding.owner_application_identity() {
            let application = graph
                .applications()
                .iter()
                .find(|value| value.identity() == application)
                .ok_or_else(|| {
                    failure(
                        operation,
                        &binding_provenance(binding, operation),
                        "cloned binding owner application must resolve",
                        Some(application.as_str()),
                    )
                })?;
            let function = application_function(graph, application, operation)?;
            if !function
                .parameter_requirements()
                .iter()
                .any(|parameter| parameter == binding.parameter_identity())
            {
                return Err(failure(
                    operation,
                    &binding_provenance(binding, operation),
                    "cloned binding parameter must belong to owner application function",
                    Some(binding.parameter_identity().as_str()),
                ));
            }
        }
    }
    for application in graph.applications() {
        for (parameter, identity) in application.parameter_assignments() {
            if let Some(binding) = graph
                .parameter_bindings()
                .iter()
                .find(|value| value.identity() == identity)
            {
                let compatible = binding
                    .owner_function_identity()
                    .map(|owner| {
                        owner == application.function_revision().identity()
                            && binding.parameter_identity() == parameter
                    })
                    .unwrap_or(false)
                    || binding
                        .owner_application_identity()
                        .map(|owner| {
                            owner == application.identity()
                                && binding.parameter_identity() == parameter
                        })
                        .unwrap_or(false);
                if !compatible {
                    return Err(failure(
                        operation,
                        application.provenance(),
                        "binding parameter and owner must match assignment",
                        Some(identity.as_str()),
                    ));
                }
            }
        }
    }
    for binding in graph.parameter_bindings() {
        if binding.is_cloned() {
            let origin = graph
                .parameter_bindings()
                .iter()
                .find(|value| Some(value.identity()) == binding.clone_origin_binding_identity())
                .ok_or_else(|| {
                    failure(
                        operation,
                        &binding_provenance(binding, operation),
                        "cloned binding origin identity must resolve",
                        binding
                            .clone_origin_binding_identity()
                            .map(|value| value.as_str()),
                    )
                })?;
            if origin.identity() == binding.identity() {
                return Err(failure(
                    operation,
                    &binding_provenance(binding, operation),
                    "cloned binding origin identity must identify another binding",
                    Some(binding.identity().as_str()),
                ));
            }
            if Some(origin.value_revision()) != binding.clone_origin_revision() {
                return Err(failure(
                    operation,
                    &binding_provenance(binding, operation),
                    "cloned binding origin revision must equal origin value revision",
                    binding.clone_origin_revision().map(|value| value.as_str()),
                ));
            }
        }
    }
    for binding in graph.parameter_bindings() {
        let references: Vec<&Application> = graph
            .applications()
            .iter()
            .filter(|application| {
                application
                    .parameter_assignments()
                    .iter()
                    .any(|(_, identity)| identity == binding.identity())
            })
            .collect();
        if binding.is_shared() && matches!(mode, ValidationMode::Complete) && references.is_empty()
        {
            return Err(failure(
                operation,
                &binding_provenance(binding, operation),
                "shared binding must have one or more application references",
                Some(binding.identity().as_str()),
            ));
        }
        let owner_parameter_reference = binding.owner_application_identity().map(|owner| {
            references.iter().any(|application| {
                application.identity() == owner
                    && application
                        .parameter_assignments()
                        .iter()
                        .any(|(parameter, identity)| {
                            parameter == binding.parameter_identity()
                                && identity == binding.identity()
                        })
            })
        });
        if binding.is_cloned() && owner_parameter_reference == Some(false) {
            return Err(failure(
                operation,
                &binding_provenance(binding, operation),
                "cloned binding must be referenced by owner application parameter assignment",
                Some(binding.identity().as_str()),
            ));
        }
    }
    if matches!(mode, ValidationMode::Complete) {
        for application in graph.applications() {
            for (_, identity) in application.parameter_assignments() {
                if !graph
                    .parameter_bindings()
                    .iter()
                    .any(|value| value.identity() == identity)
                {
                    return Err(failure(
                        operation,
                        application.provenance(),
                        "parameter binding identity must resolve",
                        Some(identity.as_str()),
                    ));
                }
            }
        }
    } else {
        validate_unresolved_bindings(graph, operation)?;
    }
    Ok(())
}

fn validate_unresolved_bindings(
    graph: &GraphDeclaration,
    operation: &str,
) -> Result<(), GraphFailure> {
    let mut unresolved: Vec<(&str, &Application, &str)> = Vec::new();
    for application in graph.applications() {
        for (parameter, binding) in application.parameter_assignments() {
            if !graph
                .parameter_bindings()
                .iter()
                .any(|value| value.identity() == binding)
            {
                unresolved.push((binding.as_str(), application, parameter.as_str()));
            }
        }
    }
    unresolved.sort_by(|left, right| left.0.cmp(right.0));
    let mut index = 0;
    while index < unresolved.len() {
        let end = unresolved[index..]
            .iter()
            .position(|entry| entry.0 != unresolved[index].0)
            .map(|offset| index + offset)
            .unwrap_or(unresolved.len());
        let entries = &unresolved[index..end];
        let same_function_parameter = entries.iter().all(|entry| {
            entry.1.function_revision().identity() == entries[0].1.function_revision().identity()
                && entry.2 == entries[0].2
        });
        let same_application_parameter = entries
            .iter()
            .all(|entry| entry.1.identity() == entries[0].1.identity() && entry.2 == entries[0].2);
        if !same_function_parameter && !same_application_parameter {
            return Err(failure(operation, entries[0].1.provenance(), "unresolved binding references must have one future shared or cloned owner and parameter", Some(entries[0].0)));
        }
        index = end;
    }
    Ok(())
}

const UNASSIGNED: usize = usize::MAX;

fn validate_cycles(graph: &GraphDeclaration, operation: &str) -> Result<(), GraphFailure> {
    let successors = application_successors(graph);
    let cyclic = cyclic_applications(&successors);
    let first = graph
        .applications()
        .iter()
        .zip(cyclic)
        .find(|(_, cyclic)| *cyclic)
        .map(|(application, _)| application);
    match first {
        Some(application) => Err(failure(
            operation,
            application.provenance(),
            "application dependency must be acyclic",
            Some(application.identity().as_str()),
        )),
        None => Ok(()),
    }
}

fn application_successors(graph: &GraphDeclaration) -> Vec<Vec<usize>> {
    let producers: BTreeMap<&str, usize> = graph
        .applications()
        .iter()
        .enumerate()
        .map(|(index, application)| (application.result_product().identity().as_str(), index))
        .collect();
    graph
        .applications()
        .iter()
        .map(|application| {
            application
                .argument_connections()
                .iter()
                .filter_map(|connection| {
                    producers
                        .get(connection.producer_product_identity().as_str())
                        .copied()
                })
                .collect()
        })
        .collect()
}

fn cyclic_applications(successors: &[Vec<usize>]) -> Vec<bool> {
    let component = strongly_connected_components(successors);
    let mut sizes = alloc::vec![0_usize; successors.len()];
    for &identifier in &component {
        sizes[identifier] += 1;
    }
    successors
        .iter()
        .zip(&component)
        .enumerate()
        .map(|(index, (targets, &identifier))| sizes[identifier] >= 2 || targets.contains(&index))
        .collect()
}

fn strongly_connected_components(successors: &[Vec<usize>]) -> Vec<usize> {
    let predecessors = transposed(successors);
    let mut component = alloc::vec![UNASSIGNED; successors.len()];
    let mut count = 0;
    for root in finishing_order(successors).into_iter().rev() {
        if component[root] != UNASSIGNED {
            continue;
        }
        component[root] = count;
        let mut pending = alloc::vec![root];
        while let Some(node) = pending.pop() {
            for &previous in &predecessors[node] {
                if component[previous] == UNASSIGNED {
                    component[previous] = count;
                    pending.push(previous);
                }
            }
        }
        count += 1;
    }
    component
}

fn finishing_order(successors: &[Vec<usize>]) -> Vec<usize> {
    let mut visited = alloc::vec![false; successors.len()];
    let mut order = Vec::with_capacity(successors.len());
    let mut frames: Vec<(usize, usize)> = Vec::new();
    for root in 0..successors.len() {
        if visited[root] {
            continue;
        }
        visited[root] = true;
        frames.push((root, 0));
        while let Some(&(node, next)) = frames.last() {
            if next < successors[node].len() {
                let child = successors[node][next];
                if let Some(frame) = frames.last_mut() {
                    frame.1 += 1;
                }
                if !visited[child] {
                    visited[child] = true;
                    frames.push((child, 0));
                }
            } else {
                order.push(node);
                frames.pop();
            }
        }
    }
    order
}

fn transposed(successors: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut predecessors: Vec<Vec<usize>> = alloc::vec![Vec::new(); successors.len()];
    for (node, targets) in successors.iter().enumerate() {
        for &target in targets {
            predecessors[target].push(node);
        }
    }
    predecessors
}

fn products(graph: &GraphDeclaration) -> Vec<&Product> {
    graph
        .source_products()
        .iter()
        .chain(
            graph
                .function_definitions()
                .iter()
                .map(FunctionDefinition::result_product),
        )
        .chain(graph.applications().iter().map(Application::result_product))
        .collect()
}
fn requirements(graph: &GraphDeclaration) -> Vec<&crate::Requirement> {
    graph
        .function_definitions()
        .iter()
        .flat_map(FunctionDefinition::argument_requirements)
        .collect()
}
fn parameters(graph: &GraphDeclaration) -> Vec<&crate::ParameterIdentity> {
    graph
        .function_definitions()
        .iter()
        .flat_map(FunctionDefinition::parameter_requirements)
        .collect()
}
fn binding_provenance(binding: &ParameterBinding, operation: &str) -> Provenance {
    Provenance::new(
        binding.identity().as_str().into(),
        binding.value_revision().as_str().into(),
        operation.into(),
    )
}
fn duplicate_provenance(
    identity: &str,
    graph_revision: &crate::GraphRevision,
    operation: &str,
) -> Provenance {
    Provenance::new(
        identity.into(),
        graph_revision.as_str().into(),
        operation.into(),
    )
}
fn failure(
    operation: &str,
    provenance: &Provenance,
    condition: &str,
    witness: Option<&str>,
) -> GraphFailure {
    GraphFailure::new(
        operation.into(),
        provenance.clone(),
        condition.into(),
        witness.map(String::from),
        Vec::new(),
    )
}
