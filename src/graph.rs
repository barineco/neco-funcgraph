use alloc::{string::String, vec::Vec};
use core::fmt;

use crate::{
    ApplicationIdentity, FunctionIdentity, GraphFailure, GraphRevision, ParameterBinding,
    ParameterBindingIdentity, ParameterIdentity, ProductIdentity, Provenance, QualifiedRevision,
    RequirementIdentity,
};

#[derive(Clone, Debug, Eq, PartialEq)]
enum ProductKind {
    Source,
    FunctionResult {
        owner_function_identity: FunctionIdentity,
    },
    ApplicationResult {
        owner_application_identity: ApplicationIdentity,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Product {
    identity: ProductIdentity,
    domain: String,
    provenance: Provenance,
    kind: ProductKind,
}

impl Product {
    pub fn source(identity: ProductIdentity, domain: String, provenance: Provenance) -> Self {
        Self {
            identity,
            domain,
            provenance,
            kind: ProductKind::Source,
        }
    }

    pub fn function_result(
        identity: ProductIdentity,
        owner_function_identity: FunctionIdentity,
        domain: String,
        provenance: Provenance,
    ) -> Self {
        Self {
            identity,
            domain,
            provenance,
            kind: ProductKind::FunctionResult {
                owner_function_identity,
            },
        }
    }

    pub fn application_result(
        identity: ProductIdentity,
        owner_application_identity: ApplicationIdentity,
        domain: String,
        provenance: Provenance,
    ) -> Self {
        Self {
            identity,
            domain,
            provenance,
            kind: ProductKind::ApplicationResult {
                owner_application_identity,
            },
        }
    }

    pub fn identity(&self) -> &ProductIdentity {
        &self.identity
    }
    pub fn domain(&self) -> &str {
        &self.domain
    }
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }
    pub fn is_source(&self) -> bool {
        matches!(self.kind, ProductKind::Source)
    }
    pub fn is_function_result(&self) -> bool {
        matches!(self.kind, ProductKind::FunctionResult { .. })
    }
    pub fn is_application_result(&self) -> bool {
        matches!(self.kind, ProductKind::ApplicationResult { .. })
    }
    pub fn owner_function_identity(&self) -> Option<&FunctionIdentity> {
        match &self.kind {
            ProductKind::FunctionResult {
                owner_function_identity,
            } => Some(owner_function_identity),
            _ => None,
        }
    }
    pub fn owner_application_identity(&self) -> Option<&ApplicationIdentity> {
        match &self.kind {
            ProductKind::ApplicationResult {
                owner_application_identity,
            } => Some(owner_application_identity),
            _ => None,
        }
    }
    #[allow(clippy::type_complexity)]
    pub fn into_parts(
        self,
    ) -> (
        ProductIdentity,
        String,
        Provenance,
        Option<FunctionIdentity>,
        Option<ApplicationIdentity>,
    ) {
        let (function, application) = match self.kind {
            ProductKind::Source => (None, None),
            ProductKind::FunctionResult {
                owner_function_identity,
            } => (Some(owner_function_identity), None),
            ProductKind::ApplicationResult {
                owner_application_identity,
            } => (None, Some(owner_application_identity)),
        };
        (
            self.identity,
            self.domain,
            self.provenance,
            function,
            application,
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Requirement {
    identity: RequirementIdentity,
    owner_function_identity: FunctionIdentity,
    domain: String,
    provenance: Provenance,
}

impl Requirement {
    pub fn new(
        identity: RequirementIdentity,
        owner_function_identity: FunctionIdentity,
        domain: String,
        provenance: Provenance,
    ) -> Self {
        Self {
            identity,
            owner_function_identity,
            domain,
            provenance,
        }
    }
    pub fn identity(&self) -> &RequirementIdentity {
        &self.identity
    }
    pub fn owner_function_identity(&self) -> &FunctionIdentity {
        &self.owner_function_identity
    }
    pub fn domain(&self) -> &str {
        &self.domain
    }
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }
    pub fn into_parts(self) -> (RequirementIdentity, FunctionIdentity, String, Provenance) {
        (
            self.identity,
            self.owner_function_identity,
            self.domain,
            self.provenance,
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum FunctionImplementation {
    Body(String),
    Primitive(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FunctionDefinition {
    function_revision: QualifiedRevision<FunctionIdentity, GraphRevision>,
    argument_requirements: Vec<Requirement>,
    parameter_requirements: Vec<ParameterIdentity>,
    result_product: Product,
    implementation: FunctionImplementation,
    provenance: Provenance,
}

impl FunctionDefinition {
    pub fn body(
        function_revision: QualifiedRevision<FunctionIdentity, GraphRevision>,
        mut argument_requirements: Vec<Requirement>,
        mut parameter_requirements: Vec<ParameterIdentity>,
        result_product: Product,
        body_identity: String,
        provenance: Provenance,
    ) -> Self {
        argument_requirements
            .sort_by(|left, right| left.identity().as_str().cmp(right.identity().as_str()));
        parameter_requirements.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        Self {
            function_revision,
            argument_requirements,
            parameter_requirements,
            result_product,
            implementation: FunctionImplementation::Body(body_identity),
            provenance,
        }
    }
    pub fn primitive(
        function_revision: QualifiedRevision<FunctionIdentity, GraphRevision>,
        mut argument_requirements: Vec<Requirement>,
        mut parameter_requirements: Vec<ParameterIdentity>,
        result_product: Product,
        primitive_identity: String,
        provenance: Provenance,
    ) -> Self {
        argument_requirements
            .sort_by(|left, right| left.identity().as_str().cmp(right.identity().as_str()));
        parameter_requirements.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        Self {
            function_revision,
            argument_requirements,
            parameter_requirements,
            result_product,
            implementation: FunctionImplementation::Primitive(primitive_identity),
            provenance,
        }
    }
    pub fn function_revision(&self) -> &QualifiedRevision<FunctionIdentity, GraphRevision> {
        &self.function_revision
    }
    pub fn argument_requirements(&self) -> &[Requirement] {
        &self.argument_requirements
    }
    pub fn parameter_requirements(&self) -> &[ParameterIdentity] {
        &self.parameter_requirements
    }
    pub fn result_product(&self) -> &Product {
        &self.result_product
    }
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }
    pub fn is_body(&self) -> bool {
        matches!(self.implementation, FunctionImplementation::Body(_))
    }
    pub fn is_primitive(&self) -> bool {
        matches!(self.implementation, FunctionImplementation::Primitive(_))
    }
    pub fn body_identity(&self) -> Option<&str> {
        match &self.implementation {
            FunctionImplementation::Body(value) => Some(value),
            _ => None,
        }
    }
    pub fn primitive_identity(&self) -> Option<&str> {
        match &self.implementation {
            FunctionImplementation::Primitive(value) => Some(value),
            _ => None,
        }
    }
    #[allow(clippy::type_complexity)]
    pub fn into_parts(
        self,
    ) -> (
        QualifiedRevision<FunctionIdentity, GraphRevision>,
        Vec<Requirement>,
        Vec<ParameterIdentity>,
        Product,
        Option<String>,
        Option<String>,
        Provenance,
    ) {
        let (body, primitive) = match self.implementation {
            FunctionImplementation::Body(value) => (Some(value), None),
            FunctionImplementation::Primitive(value) => (None, Some(value)),
        };
        (
            self.function_revision,
            self.argument_requirements,
            self.parameter_requirements,
            self.result_product,
            body,
            primitive,
            self.provenance,
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Connection {
    producer_product_identity: ProductIdentity,
    consumer_requirement_identity: RequirementIdentity,
}
impl Connection {
    pub fn new(
        producer_product_identity: ProductIdentity,
        consumer_requirement_identity: RequirementIdentity,
    ) -> Self {
        Self {
            producer_product_identity,
            consumer_requirement_identity,
        }
    }
    pub fn producer_product_identity(&self) -> &ProductIdentity {
        &self.producer_product_identity
    }
    pub fn consumer_requirement_identity(&self) -> &RequirementIdentity {
        &self.consumer_requirement_identity
    }
    pub fn into_parts(self) -> (ProductIdentity, RequirementIdentity) {
        (
            self.producer_product_identity,
            self.consumer_requirement_identity,
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Application {
    identity: ApplicationIdentity,
    function_revision: QualifiedRevision<FunctionIdentity, GraphRevision>,
    argument_connections: Vec<Connection>,
    parameter_assignments: Vec<(ParameterIdentity, ParameterBindingIdentity)>,
    result_product: Product,
    provenance: Provenance,
}
impl Application {
    pub fn new(
        identity: ApplicationIdentity,
        function_revision: QualifiedRevision<FunctionIdentity, GraphRevision>,
        mut argument_connections: Vec<Connection>,
        mut parameter_assignments: Vec<(ParameterIdentity, ParameterBindingIdentity)>,
        result_product: Product,
        provenance: Provenance,
    ) -> Self {
        argument_connections.sort_by(|left, right| {
            left.consumer_requirement_identity()
                .as_str()
                .cmp(right.consumer_requirement_identity().as_str())
                .then_with(|| {
                    left.producer_product_identity()
                        .as_str()
                        .cmp(right.producer_product_identity().as_str())
                })
        });
        parameter_assignments.sort_by(|left, right| {
            left.0
                .as_str()
                .cmp(right.0.as_str())
                .then_with(|| left.1.as_str().cmp(right.1.as_str()))
        });
        Self {
            identity,
            function_revision,
            argument_connections,
            parameter_assignments,
            result_product,
            provenance,
        }
    }
    pub fn identity(&self) -> &ApplicationIdentity {
        &self.identity
    }
    pub fn function_revision(&self) -> &QualifiedRevision<FunctionIdentity, GraphRevision> {
        &self.function_revision
    }
    pub fn argument_connections(&self) -> &[Connection] {
        &self.argument_connections
    }
    pub fn parameter_assignments(&self) -> &[(ParameterIdentity, ParameterBindingIdentity)] {
        &self.parameter_assignments
    }
    pub fn result_product(&self) -> &Product {
        &self.result_product
    }
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }
    #[allow(clippy::type_complexity)]
    pub fn into_parts(
        self,
    ) -> (
        ApplicationIdentity,
        QualifiedRevision<FunctionIdentity, GraphRevision>,
        Vec<Connection>,
        Vec<(ParameterIdentity, ParameterBindingIdentity)>,
        Product,
        Provenance,
    ) {
        (
            self.identity,
            self.function_revision,
            self.argument_connections,
            self.parameter_assignments,
            self.result_product,
            self.provenance,
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GraphDeclaration {
    revision: GraphRevision,
    function_definitions: Vec<FunctionDefinition>,
    applications: Vec<Application>,
    source_products: Vec<Product>,
    parameter_bindings: Vec<ParameterBinding>,
}
impl GraphDeclaration {
    pub fn new(
        revision: GraphRevision,
        mut function_definitions: Vec<FunctionDefinition>,
        mut applications: Vec<Application>,
        mut source_products: Vec<Product>,
        mut parameter_bindings: Vec<ParameterBinding>,
    ) -> Self {
        function_definitions.sort_by(|left, right| {
            left.function_revision()
                .identity()
                .as_str()
                .cmp(right.function_revision().identity().as_str())
        });
        applications.sort_by(|left, right| left.identity().as_str().cmp(right.identity().as_str()));
        source_products
            .sort_by(|left, right| left.identity().as_str().cmp(right.identity().as_str()));
        parameter_bindings
            .sort_by(|left, right| left.identity().as_str().cmp(right.identity().as_str()));
        Self {
            revision,
            function_definitions,
            applications,
            source_products,
            parameter_bindings,
        }
    }
    pub fn revision(&self) -> &GraphRevision {
        &self.revision
    }
    pub fn function_definitions(&self) -> &[FunctionDefinition] {
        &self.function_definitions
    }
    pub fn applications(&self) -> &[Application] {
        &self.applications
    }
    pub fn source_products(&self) -> &[Product] {
        &self.source_products
    }
    pub fn parameter_bindings(&self) -> &[ParameterBinding] {
        &self.parameter_bindings
    }
    pub fn into_parts(
        self,
    ) -> (
        GraphRevision,
        Vec<FunctionDefinition>,
        Vec<Application>,
        Vec<Product>,
        Vec<ParameterBinding>,
    ) {
        (
            self.revision,
            self.function_definitions,
            self.applications,
            self.source_products,
            self.parameter_bindings,
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApplicationDeclaration {
    source_graph_revision: GraphRevision,
    result_graph_revision: GraphRevision,
    application: Application,
}
impl ApplicationDeclaration {
    pub fn new(
        source_graph_revision: GraphRevision,
        result_graph_revision: GraphRevision,
        application: Application,
    ) -> Self {
        Self {
            source_graph_revision,
            result_graph_revision,
            application,
        }
    }
    pub fn source_graph_revision(&self) -> &GraphRevision {
        &self.source_graph_revision
    }
    pub fn result_graph_revision(&self) -> &GraphRevision {
        &self.result_graph_revision
    }
    pub fn application(&self) -> &Application {
        &self.application
    }
    pub fn into_parts(self) -> (GraphRevision, GraphRevision, Application) {
        (
            self.source_graph_revision,
            self.result_graph_revision,
            self.application,
        )
    }
}

macro_rules! failure_wrapper {
    ($name:ident) => {
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct $name {
            graph_failure: GraphFailure,
        }
        impl $name {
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
        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.graph_failure.fmt(formatter)
            }
        }
        #[cfg(feature = "std")]
        impl std::error::Error for $name {
            fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
                Some(&self.graph_failure)
            }
        }
    };
}
failure_wrapper!(GraphConstructionFailure);
failure_wrapper!(ApplicationFailure);
