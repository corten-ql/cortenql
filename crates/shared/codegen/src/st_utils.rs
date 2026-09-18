// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/st/STUtils.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 17
pub struct STContents {
    st_group_string: String,
    model: KotlinAny,
}

impl STContents {
    pub fn new(st_group_string: String, model: KotlinAny) -> Self {
        Self { st_group_string, model }
    }

    pub fn write(&self, dst: File) {
        FileOutputStream::new(dst)::todo!("translate CallExpression at Kotlin line 30");
    }

    pub fn to_string(&self) -> String { StringWriter::new()::also(todo!("translate CallableReferenceExpression at Kotlin line 40"))::to_string() }

    fn write(&self, writer: Writer) {
        let template = STGroupString::new(self.st_group_string)::get_instance_of("main".to_owned());
        template.add("mdl".to_owned(), self.model);
        let out = AutoIndentWriter::new(writer);
        out.set_line_width(STWriter::no_wrap);
        let errs = ErrorBuffer::new();
        template.write(out, errs);
        if errs.errors.is_not_empty() { todo!("map exception to Result at Kotlin line 49") };
    }
}

// Kotlin line 53
pub fn st_template(template_sig: String, template_text: String) -> String { format!("{} ::= <<\n", template_sig) + template_text.trim_indent() + "\n>>\n".to_owned() }

// Kotlin line 67
pub fn st_template(template_text: String) -> String { st_template("main(mdl)".to_owned(), template_text) }
