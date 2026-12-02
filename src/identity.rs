use alloc::string::String;

macro_rules! identity {
    ($name:ident) => {
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: String) -> Self {
                Self(value)
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }

            pub fn into_string(self) -> String {
                self.0
            }
        }
    };
}

identity!(FunctionIdentity);
identity!(ApplicationIdentity);
identity!(ProductIdentity);
identity!(RequirementIdentity);
identity!(ParameterIdentity);
identity!(ParameterBindingIdentity);
identity!(RewriteIdentity);
identity!(LearningAttemptIdentity);
identity!(ObservationProfileIdentity);
