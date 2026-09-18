// Ported from core/shared/scoping/src/main/kotlin/viaduct/scoping/SchemaScopingManifest.kt
//
// `load()` without arguments used the thread's context class loader. Rust has no ambient
// equivalent, so callers always pass the loader they captured.
use std::fmt;
use std::io::Read;

use serde::de::{DeserializeSeed, Error as _, MapAccess, SeqAccess, Visitor};
use serde::Deserializer;
use serde_json::{json, Map, Value};
use vd_shared_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};
use vd_shared_utils::class_loader::ClassLoader;

use crate::schema_scope_definitions::SchemaScopeDefinitions;
use crate::schema_scoping::SchemaScoping;

/// The manifest carrying an application's [`SchemaScoping`] beside its schema. The wire
/// shape mirrors `scopes.yaml` key for key, and both are held to the same rules.
pub struct SchemaScopingManifest;

impl SchemaScopingManifest {
    pub const RESOURCE_PATH: &'static str = "META-INF/viaduct/schema-scoping-manifest/application/generated/viaduct.core/schema-scoping.json";

    /// Lists are sorted, so the same definitions always produce the same bytes.
    pub fn encode(scoping: &SchemaScoping) -> String {
        let schemas: Vec<Value> = scoping
            .scoped_schemas
            .iter()
            .map(|(id, scopes)| json!({"id": id, "scopes": scopes}))
            .collect();
        json!({
            "schemaScopes": scoping.scope_universe,
            "scopedSchemas": schemas,
            "version": scoping.version,
        })
        .to_string()
    }

    /// Parses one manifest, naming `source` in every failure.
    pub fn parse(
        mut input: impl Read,
        source: &str,
    ) -> Result<SchemaScoping, IllegalArgumentException> {
        let unreadable = |e: &dyn fmt::Display| {
            IllegalArgumentException::new(format!(
                "{source} could not be read as a schema scoping manifest: {e}"
            ))
        };
        let mut bytes = Vec::new();
        input.read_to_end(&mut bytes).map_err(|e| unreadable(&e))?;
        let decoded = parse_strict(&bytes).map_err(|e| unreadable(&e))?;
        let scoping = SchemaScopeDefinitions::from_decoded(Some(&decoded)).map_err(|errors| {
            let lines: String =
                errors.iter().map(|e| format!("\n  - [{}] {}", e.code, e.message)).collect();
            IllegalArgumentException::new(format!(
                "{source} declares invalid schema scope definitions:{lines}"
            ))
        })?;
        if !scoping.is_scoped() {
            return Err(IllegalArgumentException::new(format!(
                "{source} declares no scope universe, so it cannot describe any scoped schema. A \
                 manifest is written only for an application that declares scopes; remove it, or \
                 declare the universe under schemaScopes in {}.",
                SchemaScopeDefinitions::SOURCE_FILE_NAME
            )));
        }
        Ok(scoping)
    }

    /// `None` when no manifest is present, the state of every unscoped application.
    pub fn load(class_loader: &dyn ClassLoader) -> Result<Option<SchemaScoping>, Throwable> {
        let found = class_loader
            .get_resources(Self::RESOURCE_PATH)
            .map_err(Throwable::from_error)?;
        match found.as_slice() {
            [] => Ok(None),
            [one] => Ok(Some(Self::parse(&*one.content, &one.url)?)),
            many => {
                let urls: Vec<&str> = many.iter().map(|r| r.url.as_str()).collect();
                Err(IllegalStateException::new(format!(
                    "Found {} {} resources on the classpath, so which scope definitions apply is \
                     ambiguous: [{}]. Exactly one Viaduct application may contribute this resource.",
                    many.len(),
                    Self::RESOURCE_PATH,
                    urls.join(", ")
                ))
                .into())
            }
        }
    }
}

/// Parses a JSON object, rejecting repeated keys at any depth and trailing content.
/// `serde_json` alone would keep the last occurrence silently.
fn parse_strict(bytes: &[u8]) -> serde_json::Result<Map<String, Value>> {
    let mut deserializer = serde_json::Deserializer::from_slice(bytes);
    let value = Strict.deserialize(&mut deserializer)?;
    deserializer.end()?;
    match value {
        Value::Object(map) => Ok(map),
        _ => Err(serde_json::Error::custom("expected a JSON object")),
    }
}

struct Strict;
impl<'de> DeserializeSeed<'de> for Strict {
    type Value = Value;
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(self)
    }
}
impl<'de> Visitor<'de> for Strict {
    type Value = Value;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value")
    }
    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_bool<E>(self, v: bool) -> Result<Value, E> {
        Ok(v.into())
    }
    fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
        Ok(v.into())
    }
    fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
        Ok(v.into())
    }
    fn visit_f64<E>(self, v: f64) -> Result<Value, E> {
        Ok(v.into())
    }
    fn visit_str<E>(self, v: &str) -> Result<Value, E> {
        Ok(v.into())
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element_seed(Strict)? {
            items.push(item);
        }
        Ok(Value::Array(items))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Value, A::Error> {
        let mut map = Map::new();
        while let Some(key) = access.next_key::<String>()? {
            if map.contains_key(&key) {
                return Err(A::Error::custom(format!("Duplicate field '{key}'")));
            }
            let value = access.next_value_seed(Strict)?;
            map.insert(key, value);
        }
        Ok(Value::Object(map))
    }
}
