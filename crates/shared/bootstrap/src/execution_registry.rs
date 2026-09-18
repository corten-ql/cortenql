// Ported from core/shared/bootstrap/src/main/kotlin/viaduct/bootstrap/ExecutionRegistry.kt
use std::collections::BTreeMap;
use std::fmt;
use std::io::Read;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

/// Stable `apiName` wire value for the default tenant API. Other tenant APIs declare
/// their own name in their own module, so this is not a registry of names.
pub const KOTLIN_API_NAME: &str = "kotlin";

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum InjectionStrategy {
    SE_DEFINED,
    NONE,
}

/// Names the property on failure, as Jackson's reference chain does.
impl<'de> Deserialize<'de> for InjectionStrategy {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match Value::deserialize(deserializer)? {
            Value::String(s) if s == "SE_DEFINED" => Ok(Self::SE_DEFINED),
            Value::String(s) if s == "NONE" => Ok(Self::NONE),
            other => Err(serde::de::Error::custom(format!(
                "injectionStrategy must be one of [SE_DEFINED, NONE], but was {other}"
            ))),
        }
    }
}

/// Upstream reports these two stages with different exception types.
#[derive(Debug)]
pub enum ExecutionRegistryError {
    /// Kotlin: `IOException`. The stream could not be read or decoded into a config.
    Decode(String),
    /// Kotlin: `IllegalArgumentException`. Decoded, but absent or unsupported.
    IllegalArgument(String),
}

impl fmt::Display for ExecutionRegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(m) | Self::IllegalArgument(m) => f.write_str(m),
        }
    }
}
impl std::error::Error for ExecutionRegistryError {}

fn current_version() -> String {
    ExecutionRegistryConfigFile::CURRENT_VERSION.to_owned()
}
fn se_defined() -> InjectionStrategy {
    InjectionStrategy::SE_DEFINED
}

/// Module index JSON emitted by build tooling and consumed by the engine at runtime.
/// Identified by `<tenant_name, api_name>`, see [`crate::config_key::ConfigKey`].
/// Unknown JSON fields are ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionRegistryConfigFile {
    /// Wire format version, so a config from a stale build fails fast in [`Self::parse`].
    #[serde(default = "current_version")]
    pub version: String,
    /// Name of the executor factory that interprets this config's entries.
    pub executor_factory: String,
    /// Optional on the wire only. `ModuleConfigSource` rejects sources that omit it.
    #[serde(default)]
    pub tenant_name: Option<String>,
    /// Optional on the wire only. `ModuleConfigSource` rejects sources that omit it.
    #[serde(default)]
    pub api_name: Option<String>,
    #[serde(default)]
    pub nodes: Vec<NodeEntryConfig>,
    #[serde(default)]
    pub fields: Vec<FieldEntryConfig>,
    /// Name of the tenant bootstrapper, if one was declared.
    #[serde(default)]
    pub bootstrap_class: Option<String>,
    /// Named fragment definitions used to resolve spreads in subquery strings.
    #[serde(default)]
    pub named_fragments: Vec<String>,
    #[serde(default = "se_defined")]
    pub injection_strategy: InjectionStrategy,
}

impl ExecutionRegistryConfigFile {
    pub const CURRENT_VERSION: &'static str = "2";
    const SERVICE_INJECTION_VERSION: &'static str = "1";

    /// A config with every optional field at its default.
    pub fn new(executor_factory: impl Into<String>) -> Self {
        Self {
            version: current_version(),
            executor_factory: executor_factory.into(),
            tenant_name: None,
            api_name: None,
            nodes: Vec::new(),
            fields: Vec::new(),
            bootstrap_class: None,
            named_fragments: Vec::new(),
            injection_strategy: InjectionStrategy::SE_DEFINED,
        }
    }

    /// The invariants Kotlin enforces in its `init` block.
    pub fn validate(&self) -> Result<(), ExecutionRegistryError> {
        if self.injection_strategy == InjectionStrategy::NONE {
            if self.bootstrap_class.is_some() {
                return Err(ExecutionRegistryError::IllegalArgument(
                    "injectionStrategy NONE requires bootstrapClass to be omitted or null".into(),
                ));
            }
            if self.version != Self::CURRENT_VERSION {
                return Err(ExecutionRegistryError::IllegalArgument(format!(
                    "injectionStrategy NONE requires execution registry version '{}'",
                    Self::CURRENT_VERSION
                )));
            }
        }
        Ok(())
    }

    pub fn require_valid_api_name(api_name: &str) -> Result<(), ExecutionRegistryError> {
        let plugin_id = api_name.split(':').next().unwrap_or(api_name);
        if is_java_identifier(api_name)
            || (is_plugin_id(plugin_id)
                && api_name == format!("{plugin_id}:{plugin_id}.gradle.plugin"))
        {
            return Ok(());
        }
        Err(ExecutionRegistryError::IllegalArgument(format!(
            "apiName must be a valid Java identifier or a versionless Gradle plugin marker \
             coordinate (<plugin-id>:<plugin-id>.gradle.plugin), but was '{api_name}'"
        )))
    }

    /// Parses one registry config. Content after the first JSON value is ignored.
    pub fn parse(input: impl Read) -> Result<Self, ExecutionRegistryError> {
        let decode = |e: serde_json::Error| ExecutionRegistryError::Decode(e.to_string());
        let document = serde_json::Deserializer::from_reader(input)
            .into_iter::<Value>()
            .next()
            .transpose()
            .map_err(decode)?
            .unwrap_or(Value::Null);
        if document.is_null() {
            return Err(ExecutionRegistryError::IllegalArgument(
                "Execution registry config file must contain a JSON object".into(),
            ));
        }
        if !document.is_object() {
            return Err(ExecutionRegistryError::Decode(
                "Cannot decode an execution registry config from a JSON value that is not an object"
                    .into(),
            ));
        }
        let has_version = document.get("version").is_some_and(|v| !v.is_null());
        let config: Self = serde_json::from_value(document).map_err(decode)?;
        // Jackson runs the constructor while decoding, so its failures are decode errors.
        config.validate().map_err(|e| ExecutionRegistryError::Decode(e.to_string()))?;
        // A v1 reader defaults a missing version and ignores injectionStrategy.
        if config.injection_strategy == InjectionStrategy::NONE && !has_version {
            return Err(ExecutionRegistryError::IllegalArgument(format!(
                "injectionStrategy NONE requires an explicit execution registry version '{}'",
                Self::CURRENT_VERSION
            )));
        }
        if config.version != Self::CURRENT_VERSION
            && config.version != Self::SERVICE_INJECTION_VERSION
        {
            return Err(ExecutionRegistryError::IllegalArgument(format!(
                "Execution registry config file version '{}' is not supported by this engine \
                 (expected '{}' or service-only '{}'). Regenerate it by re-running the \
                 Gradle/Bazel task that assembles it with a compatible Viaduct plugin.",
                config.version,
                Self::CURRENT_VERSION,
                Self::SERVICE_INJECTION_VERSION
            )));
        }
        Ok(config)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("registry configs only contain JSON data")
    }
}

/// `Character.isJavaIdentifierStart/Part` over the names this format uses.
fn is_java_identifier(s: &str) -> bool {
    let start = |c: char| c.is_alphabetic() || c == '_' || c == '$';
    let mut chars = s.chars();
    chars.next().is_some_and(start) && chars.all(|c| start(c) || c.is_numeric())
}

fn is_plugin_id(s: &str) -> bool {
    s.split('.')
        .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeEntryConfig {
    pub type_name: String,
    pub is_batching: bool,
    pub is_selective: bool,
    /// Prefix for metric tags and log labels that identifies the executor's code.
    pub attribution: String,
    /// Opaque to the engine. Read by the tenant's executor factory.
    #[serde(rename = "tenantAPIData")]
    pub tenant_api_data: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldEntryConfig {
    pub type_name: String,
    pub field_name: String,
    pub is_batching: bool,
    pub is_selective: bool,
    /// Prefix for metric tags and log labels that identifies the executor's code.
    pub attribution: String,
    /// Object-level selections required to resolve this field.
    #[serde(default)]
    pub object_selections: Option<SelectionsBlockConfig>,
    /// Query-level selections required to resolve this field.
    #[serde(default)]
    pub query_selections: Option<SelectionsBlockConfig>,
    /// Opaque to the engine. Read by the tenant's executor factory.
    #[serde(rename = "tenantAPIData")]
    pub tenant_api_data: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectionsBlockConfig {
    /// Raw fragment string, parsed without a schema during executor construction.
    pub selections: String,
    #[serde(default)]
    pub variables_providers: Vec<VariableProviderEntryConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VariableProviderEntryConfig {
    /// Variable name to encoded type expression, such as `! Boolean`.
    pub provided_variables: BTreeMap<String, String>,
    #[serde(rename = "providerVariablesAPIData")]
    pub provider_variables_api_data: ProviderVariablesAPIData,
}

/// `{ "type": "fromArgument" | "fromObjectField", "path": "..." }`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderVariablesAPIData {
    #[serde(rename = "type")]
    pub type_: String,
    pub path: String,
}
