//! Provides generated runnable metadata, provider routing, and dynamic JSON invocation.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Selects the provider family used for a generated invocation.
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderMode {
    /// Uses the function's declared fallback pool.
    #[default]
    Auto,
    /// Uses the local client matching the function's quality class.
    Local,
    /// Uses the cloud client matching the function's quality class.
    Cloud,
}

/// Quality class declared by a BAML function.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum RunnableClass {
    /// Lower-latency extraction and lightweight analysis.
    Fast,
    /// Higher-quality reasoning and synthesis.
    Smart,
}

/// Transport limits generated for one runnable.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct RunnableLimits {
    max_argument_bytes: usize,
}

impl RunnableLimits {
    pub(crate) const fn new(max_argument_bytes: usize) -> Self {
        Self { max_argument_bytes }
    }

    /// Returns the maximum encoded JSON argument size.
    pub const fn max_argument_bytes(&self) -> usize {
        self.max_argument_bytes
    }
}

/// Options applied to one generated invocation.
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq)]
pub struct InvokeOptions {
    provider: ProviderMode,
}

impl InvokeOptions {
    /// Returns a copy configured for `provider`.
    pub const fn with_provider(mut self, provider: ProviderMode) -> Self {
        self.provider = provider;
        self
    }

    /// Returns the selected provider mode.
    pub const fn provider(&self) -> ProviderMode {
        self.provider
    }
}

/// Metadata and JSON Schemas for one generated BAML function.
#[derive(Debug, Clone, Copy)]
pub struct RunnableDefinition {
    pub(crate) name: &'static str,
    pub(crate) baml_name: &'static str,
    pub(crate) description: &'static str,
    pub(crate) input_schema: &'static str,
    pub(crate) output_schema: &'static str,
    pub(crate) class: RunnableClass,
    pub(crate) limits: RunnableLimits,
    pub(crate) supports_local: bool,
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

    /// Returns the function's declared quality class.
    pub const fn class(&self) -> RunnableClass {
        self.class
    }

    /// Returns generated transport limits for this function.
    pub const fn limits(&self) -> RunnableLimits {
        self.limits
    }

    /// Returns whether this runnable can use the requested provider mode.
    pub const fn supports_provider(&self, provider: ProviderMode) -> bool {
        !matches!(provider, ProviderMode::Local) || self.supports_local
    }

    /// Resolves a provider mode to the physical BAML client override.
    pub const fn client_for(&self, provider: ProviderMode) -> Option<&'static str> {
        match (provider, self.class) {
            (ProviderMode::Auto, _) => None,
            (ProviderMode::Local, RunnableClass::Fast) => Some("OllamaFast"),
            (ProviderMode::Local, RunnableClass::Smart) => Some("OllamaSmart"),
            (ProviderMode::Cloud, RunnableClass::Fast) => Some("OpenAIFast"),
            (ProviderMode::Cloud, RunnableClass::Smart) => Some("OpenAISmart"),
        }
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
    invoke_runnable_with_options(name, arguments, InvokeOptions::default()).await
}

/// Validates and invokes a generated BAML function with explicit options.
pub async fn invoke_runnable_with_options(
    name: &str,
    arguments: Value,
    options: InvokeOptions,
) -> Result<Value, InvokeError> {
    let definition = runnable(name).ok_or_else(|| InvokeError::UnknownRunnable {
        name: name.to_string(),
    })?;
    if !definition.supports_provider(options.provider) {
        return Err(InvokeError::InvalidArguments {
            runnable: definition.name,
            message: "runnable does not support the local provider".to_string(),
        });
    }
    let argument_bytes =
        serde_json::to_vec(&arguments).map_err(|error| InvokeError::InvalidArguments {
            runnable: definition.name,
            message: error.to_string(),
        })?;
    if argument_bytes.len() > definition.limits.max_argument_bytes {
        return Err(InvokeError::InvalidArguments {
            runnable: definition.name,
            message: format!(
                "arguments exceed the {}-byte limit",
                definition.limits.max_argument_bytes
            ),
        });
    }
    crate::generated_runnables::invoke_generated(
        definition.name,
        arguments,
        definition.client_for(options.provider),
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_modes_preserve_runnable_class() {
        let fast = RunnableDefinition {
            name: "fast",
            baml_name: "Fast",
            description: "fast",
            input_schema: "{}",
            output_schema: "{}",
            class: RunnableClass::Fast,
            limits: RunnableLimits::new(10),
            supports_local: true,
        };
        let smart = RunnableDefinition {
            class: RunnableClass::Smart,
            ..fast
        };

        assert_eq!(fast.client_for(ProviderMode::Auto), None);
        assert_eq!(fast.client_for(ProviderMode::Local), Some("OllamaFast"));
        assert_eq!(fast.client_for(ProviderMode::Cloud), Some("OpenAIFast"));
        assert_eq!(smart.client_for(ProviderMode::Local), Some("OllamaSmart"));
        assert_eq!(smart.client_for(ProviderMode::Cloud), Some("OpenAISmart"));
        let cloud_only = RunnableDefinition {
            supports_local: false,
            ..fast
        };
        assert!(!cloud_only.supports_provider(ProviderMode::Local));
        assert!(cloud_only.supports_provider(ProviderMode::Auto));
    }
}
