// Ported from GraphiQLHtmlTest.kt
use crate::graphiql_html::{graphiql_html, graphiql_resource, GraphiQLHtmlConfig};

#[test]
fn the_default_page() {
    let html = graphiql_html(&GraphiQLHtmlConfig::default());
    for part in [
        "<title>GraphiQL - Cortenql</title>",
        "title: \"GraphiQL - Cortenql\",",
        "Welcome to Cortenql GraphiQL",
        "storageKey: window.location.origin,",
        "<script src=\"https://unpkg.com/@babel/standalone@",
        "</html>",
    ] {
        assert!(html.contains(part), "{part}");
    }
}

#[test]
fn files_that_the_page_loads_are_there() {
    let html = graphiql_html(&GraphiQLHtmlConfig::default());
    let paths = html.split(['"', '\'']).filter(|it| it.starts_with("/js/") || it.starts_with("/favicon"));
    let paths: Vec<_> = paths.collect();
    assert_eq!(["/favicon.svg", "/favicon.ico", "/js/jsx-loader.js", "/js/global-id-plugin.jsx"], paths[..]);
    for path in paths {
        assert!(graphiql_resource(path).is_some_and(|file| !file.is_empty()), "{path}");
    }
    assert!(graphiql_resource("/js/other.js").is_none());
}

#[test]
fn values_of_the_application_are_escaped() {
    let html = graphiql_html(&GraphiQLHtmlConfig {
        title: r#"GraphiQL <"quoted"> & $1 it's"#.into(),
        default_query: "query Escaped { field }\r\n\t\u{1}</script>&".into(),
        storage_key: Some(r#"key"with\escapes"#.into()),
    });
    for part in [
        "<title>GraphiQL &lt;&quot;quoted&quot;&gt; &amp; $1 it&#39;s</title>",
        r#"title: "GraphiQL \u003C\"quoted\"\u003E \u0026 $1 it's","#,
        r#"defaultQuery: "query Escaped { field }\r\n\t\u0001\u003C/script\u003E\u0026","#,
        r#"storageKey: "key\"with\\escapes","#,
    ] {
        assert!(html.contains(part), "{part}");
    }
    assert!(!html.contains("storageKey: window.location.origin"));
}
