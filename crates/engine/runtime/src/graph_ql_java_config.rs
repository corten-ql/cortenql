// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/graphql_java/GraphQLJavaConfig.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
#[derive(Debug, Clone, PartialEq)]
pub struct GraphQLJavaConfig {
    pub parser_options: Option<ParserOptions>,
    pub input_interceptor: Option<InputInterceptor>,
    pub introspection_enabled: Option<bool>,
}

impl GraphQLJavaConfig {
    pub fn new(parser_options: Option<ParserOptions>, input_interceptor: Option<InputInterceptor>, introspection_enabled: Option<bool>) -> Self {
        Self { parser_options, input_interceptor, introspection_enabled }
    }

    pub fn as_map(&self) -> HashMap<KotlinAny, Option<KotlinAny>> {
        let map = HashMap::new();
        if self.parser_options != None {
            map.put(todo!("translate ClassLiteralExpression at Kotlin line 24").java, self.parser_options);
        };
        if self.input_interceptor != None {
            map.put(todo!("translate ClassLiteralExpression at Kotlin line 27").java, self.input_interceptor);
        };
        if self.introspection_enabled != None {
            map.put(Introspection::introspection_disabled, !self.introspection_enabled);
        };
        map.put(QueryComplexityLimits::key, QueryComplexityLimits::none);
        map.put(GoodFaithIntrospection::good_faith_introspection_disabled, true);
        return map.to_map();
    }
}

pub struct GraphQLJavaConfig_Companion {
    pub none: GraphQLJavaConfig,
    pub default: GraphQLJavaConfig,
}

impl GraphQLJavaConfig_Companion {
    pub fn new() -> Self {
        Self { none: GraphQLJavaConfig::new(None, None, None), default: GraphQLJavaConfig::new(ParserOptions::get_default_sdl_parser_options(), LegacyInputInterceptor, true) }
    }
}
