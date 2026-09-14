use serde_json::Value;

/// Metadata and JSON Schemas for one generated BAML function.
#[derive(Debug, Clone, Copy)]
pub struct RunnableDefinition {
    pub(crate) name: &'static str,
    pub(crate) baml_name: &'static str,
    pub(crate) description: &'static str,
    pub(crate) input_schema: &'static str,
    pub(crate) output_schema: &'static str,
}

impl RunnableDefinition {
    /// Returns the stable lower-snake-case tool name.
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Returns the original generated BAML function name.
    pub const fn baml_name(&self) -> &'static str {
        self.baml_name
    }

    /// Returns the generated tool description.
    pub const fn description(&self) -> &'static str {
        self.description
    }

    /// Returns the function's object-shaped input schema.
    pub fn input_schema(&self) -> Result<Value, serde_json::Error> {
        serde_json::from_str(self.input_schema)
    }

    /// Returns the function's output schema.
    pub fn output_schema(&self) -> Result<Value, serde_json::Error> {
        serde_json::from_str(self.output_schema)
    }
}

/// Failure returned while resolving, validating, or executing a runnable.
#[derive(Debug, thiserror::Error)]
pub enum InvokeError {
    /// The requested runnable does not exist.
    #[error("unknown runnable: {name}")]
    UnknownRunnable { name: String },
    /// JSON arguments do not match the generated function signature.
    #[error("invalid arguments for {runnable}: {message}")]
    InvalidArguments {
        runnable: &'static str,
        message: String,
    },
    /// The configured LLM providers could not execute the function.
    #[error("execution failed for {runnable}: {message}")]
    Execution {
        runnable: &'static str,
        message: String,
    },
    /// The typed BAML result could not be converted to JSON.
    #[error("serialization failed for {runnable}: {message}")]
    Serialization {
        runnable: &'static str,
        message: String,
    },
}

/// Returns every generated BAML runnable in stable name order.
pub fn runnables() -> &'static [RunnableDefinition] {
    crate::generated_runnables::RUNNABLES
}

/// Resolves a runnable by stable, original, or `baml:`-prefixed name.
pub fn runnable(name: &str) -> Option<&'static RunnableDefinition> {
    runnables().iter().find(|definition| {
        definition.name == name
            || definition.baml_name == name
            || name
                .strip_prefix("baml:")
                .is_some_and(|raw| raw == definition.baml_name)
    })
}

/// Validates JSON arguments and invokes the matching generated BAML function.
pub async fn invoke_runnable(name: &str, arguments: Value) -> Result<Value, InvokeError> {
    let definition = runnable(name).ok_or_else(|| InvokeError::UnknownRunnable {
        name: name.to_string(),
    })?;
    crate::generated_runnables::invoke_generated(definition.name, arguments).await
}
