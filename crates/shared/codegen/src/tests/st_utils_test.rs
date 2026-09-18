// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/st/STUtilsTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct STUtilsTest {

}

impl STUtilsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn st_contents_to_string(&self) {
        let contents = STContents::new(st_template("{<mdl>}".to_owned()), "FOO".to_owned());
        assert_eq!("{FOO}".to_owned(), contents.to_string());
    }

    pub fn st_contents_indentation(&self) {
        let contents = STContents::new(st_template(todo!("translate StringTemplateExpression at Kotlin line 19")), vec!["a".to_owned(), "b".to_owned(), "c".to_owned()]);
        let exp = todo!("translate StringTemplateExpression at Kotlin line 27").trim_indent();
        todo!("translate BinaryExpression at Kotlin line 34");
    }

    pub fn st_contents_write_file(&self) {
        let contents = STContents::new(st_template("{<mdl>}".to_owned()), "FOO".to_owned());
        let f = File::create_temp_file("test".to_owned(), None)::todo!("translate CallExpression at Kotlin line 40");
        contents.write(f);
        assert_eq!("{FOO}".to_owned(), f.read_text());
    }

    pub fn st_template(&self) {
        let tmpl = st_template("{<mdl>}".to_owned());
        let exp = todo!("translate StringTemplateExpression at Kotlin line 48").trim_indent();
        assert_eq!(exp, tmpl);
    }

    pub fn st_template_with_template_sig(&self) {
        let tmpl = st_template("fn(x)".to_owned(), "{<x>}".to_owned());
        let exp = todo!("translate StringTemplateExpression at Kotlin line 60").trim_indent();
        assert_eq!(exp, tmpl);
    }
}
