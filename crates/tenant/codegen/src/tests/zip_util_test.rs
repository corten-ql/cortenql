// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/cli/ZipUtilTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 13
pub struct ZipUtilTest {
    pub temp_dir: File,
}

impl ZipUtilTest {
    pub fn new() -> Self {
        Self { temp_dir: todo!("derive property at Kotlin line 14") }
    }

    pub fn zip_and_write_children_as_root_archives_only_root_children(&self) {
        let source = self.temp_dir.resolve("generated".to_owned()).todo!("translate CallExpression at Kotlin line 19");
        source.resolve("Root.class".to_owned()).write_text("root".to_owned());
        source.resolve("nested".to_owned()).todo!("translate CallExpression at Kotlin line 21").resolve("Nested.class".to_owned()).write_text("nested".to_owned());
        let output = self.temp_dir.resolve("root.zip".to_owned());
        output.zip_and_write_children_as_root(source);
        ZipFile::new(output)::todo!("translate CallExpression at Kotlin line 28");
    }

    pub fn zip_and_write_children_strips_source_directory_prefix(&self) {
        let source = self.temp_dir.resolve("generated".to_owned()).todo!("translate CallExpression at Kotlin line 40");
        source.resolve("TopLevel.class".to_owned()).write_text("top-level".to_owned());
        source.resolve("nested".to_owned()).todo!("translate CallExpression at Kotlin line 42").resolve("Nested.class".to_owned()).write_text("nested".to_owned());
        let output = self.temp_dir.resolve("children.zip".to_owned());
        output.zip_and_write_children(source);
        ZipFile::new(output)::todo!("translate CallExpression at Kotlin line 49");
    }
}
