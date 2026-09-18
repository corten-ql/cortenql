// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/util/FlagFileReaderUtil.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub fn should_use_binary_schema(flag_file: Option<File>) -> bool {
    if flag_file == None { return false };
    return todo!("translate SafeQualifiedExpression at Kotlin line 7").unwrap_or_else(|| false);
}

// Kotlin line 10
pub fn has_binary_schema_flag(flag_file: Option<File>) -> bool {
    if flag_file == None { return false };
    return parse_python_dict(flag_file).contains_key("enable_binary_schema".to_owned());
}

// Kotlin line 20
pub fn parse_python_dict(file: File) -> HashMap<String, String> {
    let content = file.read_text();
    let dict_content = content.substring_after("{".to_owned()).substring_before("}".to_owned());
    return todo!("translate StringTemplateExpression at Kotlin line 29").to_regex().find_all(dict_content).todo!("translate CallExpression at Kotlin line 31");
}
