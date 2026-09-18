// Draft only. Source core/tenant/ksp/src/main/kotlin/viaduct/ksp/ResolverSymbolExtensions.kt
use std::collections::{HashMap, HashSet};
use vd_shared_graphql::selections_parser_utils::SelectionsParserUtils;

// Kotlin line 6
pub fn extract_type_name_from_base_class(receiver: KSClassDeclaration) -> String {
    let super_types = self.super_types.to_list();
    let base_class_declaration = todo!("translate CallExpression at Kotlin line 11");
    let resolver_for_annotation = todo!("translate CallExpression at Kotlin line 15");
    let type_name_arg = todo!("translate CallExpression at Kotlin line 21");
    return type_name_arg.value.to_string();
}

// Kotlin line 28
pub fn convert_to_full_fragment(fragment_string: String, type_name: String) -> String {
    if !SelectionsParserUtils::is_shorthand_form(fragment_string) {
        return fragment_string.trim();
    };
    todo!("translate CallExpression at Kotlin line 41");
    return SelectionsParserUtils::wrap_shorthand_as_fragment(fragment_string, type_name);
}
