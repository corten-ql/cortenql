// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/DocumentRewriterHelper.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub struct DocumentRewriterHelper {

}

impl DocumentRewriterHelper {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct DocumentRewriterHelper_Companion {
    pub alpha_rename_separator: String,
}

impl DocumentRewriterHelper_Companion {
    pub fn new() -> Self {
        Self { alpha_rename_separator: "_zzz_".to_owned() }
    }

    pub fn rewrite_field_name(&self, prefix: String, field: Field) -> String {
        return todo!("translate StringTemplateExpression at Kotlin line 13");
    }

    fn name_with_alias(&self) -> Inferred { if alias != None && alias != "".to_owned() {
        format!("{}{}{}", name, self.alpha_rename_separator, alias);
    } else {
        name;
    } }
}
