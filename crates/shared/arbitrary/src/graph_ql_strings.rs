// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/GraphQLStrings.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;

// Kotlin line 14
pub fn name_start_ranges() -> Vec<CharRange> { vec!['A' ..= 'Z', 'a' ..= 'z', '_' ..= '_'] }

// Kotlin line 21
pub fn name_continue_ranges() -> Vec<CharRange> { name_start_ranges.plus_element('0' ..= '9') }

// Kotlin line 24
pub fn builtin_type_names() -> Inferred { set_of("Boolean".to_owned(), "Float".to_owned(), "ID".to_owned(), "Int".to_owned(), "String".to_owned()) }

// Kotlin line 26
pub fn banned_enum_values() -> Inferred { set_of("true".to_owned(), "false".to_owned(), "null".to_owned()) }

// Kotlin line 30
pub fn graph_ql_name(receiver: Companion, length: IntRange) -> Arb<String> {
    let name_start: Arb<char> = Arb::char(name_start_ranges);
    let name_continue = Arb::char_array(Arb::int(length)::todo!("translate CallExpression at Kotlin line 39"), Arb::char(name_continue_ranges));
    return Arb::todo!("translate CallExpression at Kotlin line 44")::todo!("translate CallExpression at Kotlin line 49");
}

// Kotlin line 57
fn graph_ql_field_name(receiver: Companion, length: IntRange) -> Arb<String> { graph_ql_name(length).todo!("translate CallExpression at Kotlin line 59") }

// Kotlin line 63
pub fn graph_ql_field_name(receiver: Companion, cfg: Config) -> Arb<String> { graph_ql_field_name(cfg[FieldNameLength]).filter(cfg) }

// Kotlin line 72
pub fn graph_ql_argument_name(receiver: Companion, cfg: Config) -> Arb<String> { graph_ql_field_name(cfg[FieldNameLength]).filter(cfg) }

// Kotlin line 75
pub fn graph_ql_enum_value_name(receiver: Companion, cfg: Config) -> Arb<String> { graph_ql_name(cfg[FieldNameLength]).filter(cfg).todo!("translate CallExpression at Kotlin line 79") }

// Kotlin line 81
pub fn graph_ql_description(receiver: Companion, cfg: Config) -> Arb<String> { Arb::string(cfg[DescriptionLength]) }

// Kotlin line 84
fn filter(receiver: Arb<String>, cfg: Config) -> Arb<String> {
    let ban = cfg[BanFieldNames];
    return if ban.is_empty() {
        self;
    } else {
        todo!("translate CallExpression at Kotlin line 89");
    };
}
