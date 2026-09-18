// Draft only. Source core/service/wiring/src/test/kotlin/viaduct/service/wiring/graphiql/GraphiQLHtmlTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct GraphiQLHtmlTest {

}

impl GraphiQLHtmlTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn graphi_ql_html_returns_html_containing_graphiql(&self) {
        let html = graphi_ql_html();
        assert!(html.is_not_blank());
        assert!(html.contains("graphiql".to_owned(), true));
    }

    pub fn graphi_ql_html_references_only_bundled_local_scripts(&self) {
        let local_scripts = Regex::new(todo!("translate StringTemplateExpression at Kotlin line 18"))::find_all(graphi_ql_html())::todo!("translate CallExpression at Kotlin line 18")::to_list();
        assert!(local_scripts.is_not_empty());
        local_scripts.todo!("translate CallExpression at Kotlin line 21");
    }

    pub fn graphi_ql_html_loads_babel_for_the_jsx_loader(&self) {
        let babel_script = Regex::new(todo!("translate StringTemplateExpression at Kotlin line 26"));
        assert!(babel_script.contains_match_in(graphi_ql_html()));
    }

    pub fn graphi_ql_html_returns_generic_defaults_when_no_config_is_provided(&self) {
        let html = graphi_ql_html();
        assert!(html.contains("<title>GraphiQL - Viaduct</title>".to_owned()));
        assert!(html.contains("Welcome to Viaduct GraphiQL".to_owned()));
        assert!(html.contains("storageKey: window.location.origin".to_owned()));
    }

    pub fn graphi_ql_html_applies_caller_provided_title_query_and_storage_key(&self) {
        let html = graphi_ql_html(GraphiQLHtmlConfig::new("GraphiQL - ktor-starter".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 45").trim_indent(), "ktor-starter".to_owned()));
        assert!(html.contains("<title>GraphiQL - ktor-starter</title>".to_owned()));
        assert!(html.contains("query HelloWorld".to_owned()));
        assert!(html.contains("greeting".to_owned()));
        assert!(html.contains("author".to_owned()));
        assert!(html.contains("storageKey: \"ktor-starter\"".to_owned()));
        assert_false(html.contains("storageKey: window.location.origin".to_owned()));
    }

    pub fn graphi_ql_html_escapes_caller_provided_values(&self) {
        let html = graphi_ql_html(GraphiQLHtmlConfig::new(todo!("translate StringTemplateExpression at Kotlin line 67"), "query Escaped { field }\n</script>".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 69")));
        assert!(html.contains("<title>GraphiQL &lt;&quot;quoted&quot;&gt; &amp; test</title>".to_owned()));
        assert!(html.contains("defaultQuery: \"query Escaped { field }\\n".to_owned()));
        assert!(html.contains("\\".to_owned() + "u003C/script\\".to_owned() + "u003E".to_owned()));
        assert!(html.contains("storageKey: \"key\\\"with\\\\escapes\"".to_owned()));
    }
}
