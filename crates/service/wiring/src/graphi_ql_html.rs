// Draft only. Source core/service/wiring/src/main/kotlin/viaduct/service/wiring/graphiql/GraphiQLHtml.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 7
pub const DEFAULT_GRAPHIQL_TITLE: &'static str = "GraphiQL - Viaduct";

// Kotlin line 8
pub const DEFAULT_GRAPHIQL_QUERY: &'static str = """# Welcome to Viaduct GraphiQL!
#
# Start typing your GraphQL query here.
# Press Ctrl+Space for autocomplete.
# Click the Docs button to explore the schema.
# Use the Global ID Utils plugin (key icon) to encode/decode Viaduct Global IDs.

query {
  # Your query here
}
""";

// Kotlin line 20
pub fn graphi_ql_config_regex() -> Inferred { Regex::new(todo!("translate StringTemplateExpression at Kotlin line 21")) }

// Kotlin line 24
pub struct GraphiQLHtmlConfig {
    pub title: String,
    pub default_query: String,
    pub storage_key: Option<String>,
}

impl GraphiQLHtmlConfig {
    pub fn new(title: String, default_query: String, storage_key: Option<String>) -> Self {
        Self { title, default_query, storage_key }
    }
}

// Kotlin line 34
pub fn graphi_ql_html() -> String { graphi_ql_html(GraphiQLHtmlConfig::new()) }

// Kotlin line 43
pub fn graphi_ql_html(config: GraphiQLHtmlConfig) -> String {
    let resource_path = "/graphiql/index.html".to_owned();
    let html = todo!("translate SafeQualifiedExpression at Kotlin line 47").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 49"));
    let configured_html = graphi_ql_config_regex.todo!("translate CallExpression at Kotlin line 54");
    if configured_html == html {
        todo!("map exception to Result at Kotlin line 56");
    };
    return configured_html.replace(Regex::new(todo!("translate StringTemplateExpression at Kotlin line 60")), todo!("translate StringTemplateExpression at Kotlin line 61"));
}

// Kotlin line 65
fn render_config(config: GraphiQLHtmlConfig) -> String { todo!("translate StringTemplateExpression at Kotlin line 66").trim_indent() }

// Kotlin line 74
fn to_html_escaped(receiver: String) -> String { todo!("translate CallExpression at Kotlin line 75") }

// Kotlin line 88
fn to_java_script_string_literal(receiver: String) -> String { todo!("translate CallExpression at Kotlin line 89") }
