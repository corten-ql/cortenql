//! The GraphiQL IDE. It sends its requests to `/graphql`.

/// What the editor shows when the browser has no saved query.
const DEFAULT_QUERY: &str = "# Welcome to Cortenql GraphiQL!
#
# Start typing your GraphQL query here.
# Press Ctrl+Space for autocomplete.
# Click the Docs button to explore the schema.
# Use the Global ID Utils plugin (key icon) to encode/decode Cortenql Global IDs.

query {
  # Your query here
}
";
/// The page, with a placeholder configuration between `CONFIG_START` and `CONFIG_END`.
const HTML: &str = include_str!("../resources/graphiql/index.html");
const CONFIG_START: &str = "const graphiQLConfig = /* VIADUCT_GRAPHIQL_CONFIG_START */";
const CONFIG_END: &str = "/* VIADUCT_GRAPHIQL_CONFIG_END */;";

/// The settings of the GraphiQL page. The default has the title `GraphiQL - Cortenql` and a welcome query.
#[derive(Debug, Clone)]
pub struct GraphiQLHtmlConfig {
    /// The title of the page.
    pub title: String,
    /// What the editor shows at first.
    pub default_query: String,
    /// Under which name the browser keeps the state of the IDE. By default, that is the origin.
    pub storage_key: Option<String>,
}
impl Default for GraphiQLHtmlConfig {
    fn default() -> Self {
        Self { title: "GraphiQL - Cortenql".into(), default_query: DEFAULT_QUERY.into(), storage_key: None }
    }
}

/// The HTML of the GraphiQL page for these settings. The page sends its requests to `/graphql` and also needs
/// the files of [`graphiql_resource`]. The title and the query are escaped.
///
/// ```ignore
/// Router::new()
///     .route("/graphql", post(graphql))
///     .route("/graphiql", get(|| async { Html(graphiql_html(&GraphiQLHtmlConfig::default())) }))
///     .fallback(resource)
/// ```
pub fn graphiql_html(config: &GraphiQLHtmlConfig) -> String {
    let storage_key = config.storage_key.as_deref().map(to_javascript_string);
    let script = format!(
        "{CONFIG_START} {{\n  title: {},\n  defaultQuery: {},\n  storageKey: {},\n}} {CONFIG_END}",
        to_javascript_string(&config.title),
        to_javascript_string(&config.default_query),
        storage_key.as_deref().unwrap_or("window.location.origin")
    );
    let html = replace_between(HTML, CONFIG_START, CONFIG_END, &script);
    replace_between(&html, "<title>", "</title>", &format!("<title>{}</title>", to_html(&config.title)))
}

/// A file that the page loads, by its path: `/favicon.ico`, `/favicon.svg` or one in `/js/`.
/// Upstream, applications find them on the class path.
pub fn graphiql_resource(path: &str) -> Option<&'static [u8]> {
    Some(match path {
        "/favicon.ico" => include_bytes!("../resources/graphiql/favicon.ico"),
        "/favicon.svg" => include_bytes!("../resources/graphiql/favicon.svg"),
        "/js/global-id-plugin.jsx" => include_bytes!("../resources/graphiql/js/global-id-plugin.jsx"),
        "/js/jsx-loader.js" => include_bytes!("../resources/graphiql/js/jsx-loader.js"),
        _ => return None,
    })
}

/// Replaces the first text from `start` to `end`, including both.
fn replace_between(text: &str, start: &str, end: &str, replacement: &str) -> String {
    let (before, rest) = text.split_once(start).expect("the page has this marker");
    let (_, after) = rest.split_once(end).expect("the page has this marker");
    [before, replacement, after].concat()
}

/// The text with the characters that have a meaning in HTML escaped.
fn to_html(text: &str) -> String {
    let mut html = String::new();
    for c in text.chars() {
        match c {
            '&' => html.push_str("&amp;"),
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            '"' => html.push_str("&quot;"),
            '\'' => html.push_str("&#39;"),
            c => html.push(c),
        }
    }
    html
}

/// A string literal that can not end the script element.
fn to_javascript_string(text: &str) -> String {
    let mut literal = String::from('"');
    for c in text.chars() {
        match c {
            '\\' => literal.push_str("\\\\"),
            '"' => literal.push_str("\\\""),
            '\n' => literal.push_str("\\n"),
            '\r' => literal.push_str("\\r"),
            '\t' => literal.push_str("\\t"),
            '<' => literal.push_str("\\u003C"),
            '>' => literal.push_str("\\u003E"),
            '&' => literal.push_str("\\u0026"),
            c if c.is_control() => literal.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => literal.push(c),
        }
    }
    literal.push('"');
    literal
}
