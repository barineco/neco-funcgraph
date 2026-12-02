# neco-funcgraph

[日本語](README-ja.md)

## Overview

neco-funcgraph provides the semantic core for typed function definitions, individual applications, parameter bindings, and versioned finite function graphs. Identities, revisions, domains, bodies, and primitives are opaque text, and domains are compared by exact equality. The crate validates graph structure only; function execution, parameter value storage, rendering, and persistence belong to consumers.

The crate has no external dependencies, and supports `no_std` with `alloc` when default features are disabled:

- `std` (enabled by default): Implements `std::error::Error` for the failure types
- `--no-default-features`: Builds as `no_std`

## Usage

```rust
use neco_funcgraph::{
    construct_graph, Application, ApplicationIdentity, FunctionDefinition, FunctionIdentity,
    GraphDeclaration, GraphRevision, Product, ProductIdentity, Provenance, QualifiedRevision,
};

fn main() -> Result<(), neco_funcgraph::GraphConstructionFailure> {
    let provenance = Provenance::new("example".into(), "v1".into(), "constant".into());
    let function = QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
        FunctionIdentity::new("source".into()), GraphRevision::new("v1".into()),
    );
    let definition = FunctionDefinition::primitive(
        function.clone(), vec![], vec![],
        Product::function_result(
            ProductIdentity::new("source-result".into()),
            FunctionIdentity::new("source".into()), "number".into(), provenance.clone(),
        ),
        "constant".into(), provenance.clone(),
    );
    let application = Application::new(
        ApplicationIdentity::new("first".into()), function, vec![], vec![],
        Product::application_result(
            ProductIdentity::new("first-result".into()),
            ApplicationIdentity::new("first".into()), "number".into(), provenance.clone(),
        ),
        provenance,
    );
    let graph = construct_graph(GraphDeclaration::new(
        GraphRevision::new("graph-v1".into()), vec![definition], vec![application], vec![], vec![],
    ))?;
    assert_eq!(graph.applications().len(), 1);
    Ok(())
}
```

## Public API

| Item | Description |
|------|-------------|
| `FunctionDefinition` | Version-qualified function with argument and parameter requirements, a result product, and an opaque body or primitive identity |
| `Application` | Individual application of a function revision, with argument connections and parameter assignments |
| `Product` | Domain-labelled source, function result, or application result |
| `Requirement`, `Connection` | Function-owned argument requirement and directed argument connection |
| `ParameterBinding` | Shared function-owned or cloned application-owned parameter binding |
| `GraphDeclaration` | Finite graph with deterministically ordered collections |
| `ApplicationDeclaration`, `ParameterBindingDeclaration` | Requests naming the source and result graph revisions |
| `construct_graph` | Validates a complete graph and returns its declaration |
| `apply_function` | Adds an application and validates the resulting transitional graph |
| `bind_parameter` | Adds a binding and validates the resulting transitional graph |
| Identity types | Opaque typed identities |
| `GraphRevision`, `ParameterStoreRevision` | Opaque graph and parameter store revisions |
| `QualifiedRevision`, `LearningStateRevision` | Identity-qualified revision, and a paired graph and parameter store revision |
| `Provenance` | Source identity, source revision, and derivation |
| `GraphFailure` | Operation, operand provenance, violated condition, optional witness, and contributing failures |
| `GraphConstructionFailure` | Failure wrapper for `construct_graph` |
| `ApplicationFailure` | Failure wrapper for `apply_function` |
| `ParameterBindingFailure` | Failure wrapper for `bind_parameter` |

Each wrapper exposes the original failure through `graph_failure()` and `into_graph_failure()`.

Validation rejects duplicate identities, inconsistent ownership, unresolved or mismatched function revisions, incomplete or mismatched connections and assignments, domain mismatches, unresolved bindings, and cyclic application dependencies. Argument producers must be source products or application results.

Adding an application or a binding requires the request's source revision to equal the input graph revision and its result revision to differ from it. The result is a transitional graph, which tolerates unreferenced shared bindings and unresolved binding references that agree on a possible future owner and parameter; pass it to `construct_graph` before using it as a complete graph.

## Revision issuer module

The hidden module `__private` is not an API for users of function graphs. It serves the crates that issue function graph revisions, and its signatures may change in any release.

- `qualified_revision_from_parts`: Builds a `QualifiedRevision` from caller-supplied identity and revision types
- `mismatch_witness`: Encodes expected and actual text with byte lengths
- `validate_partial_graph`: Validates a graph that is still being edited

## License

MIT
