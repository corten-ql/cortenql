// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/InputGenTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::st_utils::STContents;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 8
pub struct InputGenTest {

}

impl InputGenTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn gen_input(&self, sdl: String, typename: String) -> STContents {
        let schema = mk_schema(sdl);
        let builder = mk_kotlin_grt_files_builder(schema);
        let def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 15");
        let desc = InputTypeDescriptor::new(def.name, def.fields, def);
        return builder.input_kotlin_gen(desc, "viaduct.api.types.Input".to_owned());
    }

    fn gen_arguments(&self, sdl: String, type_name: String, field_name: String) -> STContents {
        let schema = mk_schema(sdl);
        let builder = mk_kotlin_grt_files_builder(schema);
        let type_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 27");
        let field = type_def.fields.todo!("translate CallExpression at Kotlin line 28");
        let class_name = todo!("translate StringTemplateExpression at Kotlin line 29");
        let desc = InputTypeDescriptor::new(class_name, field.args, None, field);
        return builder.input_kotlin_gen(desc, "viaduct.api.types.Arguments".to_owned(), field);
    }

    pub fn generates_reflection(&self) {
        let result = gen_input(todo!("translate StringTemplateExpression at Kotlin line 37").trim_indent(), "Input".to_owned()).to_string();
        assert!(result.contains("object Reflection : viaduct.api.reflect.Type<pkg.Input>".to_owned()));
        assert!(result.contains("object Fields".to_owned()));
    }

    pub fn arguments_builder_uses_explicit_type_name_and_field_name(&self) {
        let result = gen_arguments(todo!("translate StringTemplateExpression at Kotlin line 50").trim_indent(), "MyType".to_owned(), "myField".to_owned()).to_string();
        assert!(result.contains(todo!("translate StringTemplateExpression at Kotlin line 58")), format!("Expected explicit name/typeName/fieldName call, got:\n{}", result));
    }

    pub fn arguments_builder_with_underscore_type_name_uses_explicit_params(&self) {
        let result = gen_arguments(todo!("translate StringTemplateExpression at Kotlin line 66").trim_indent(), "Under_Score".to_owned(), "someField".to_owned()).to_string();
        assert!(result.contains(todo!("translate StringTemplateExpression at Kotlin line 74")), format!("Expected explicit name/typeName/fieldName call for underscore type, got:\n{}", result));
    }

    pub fn input_builder_still_uses_input_object_input_type_with_class_name(&self) {
        let result = gen_input(todo!("translate StringTemplateExpression at Kotlin line 82").trim_indent(), "MyInput".to_owned()).to_string();
        assert!(result.contains(todo!("translate StringTemplateExpression at Kotlin line 89")), format!("Expected inputObjectInputType call for Input type, got:\n{}", result));
    }

    pub fn generates_of_factory_object(&self) {
        let result = gen_input(todo!("translate StringTemplateExpression at Kotlin line 97").trim_indent(), "MyInput".to_owned()).to_string();
        assert!(result.contains("object of".to_owned()), format!("Expected 'object of' factory singleton, got:\n{}", result));
        assert!(result.contains("operator fun invoke(context: ExecutionContext, block: Builder.() -> Unit): MyInput".to_owned()), format!("Expected invoke operator with builder-lambda signature, got:\n{}", result));
        assert!(result.contains("Builder(context).apply(block).build()".to_owned()), format!("Expected of body to construct builder, apply block, and build, got:\n{}", result));
    }

    pub fn builder_implements_input_value_builder(&self) {
        let result = gen_input(todo!("translate StringTemplateExpression at Kotlin line 120").trim_indent(), "MyInput".to_owned()).to_string();
        assert!(result.contains("InputValueBuilder<MyInput>".to_owned()), format!("Expected Builder to implement InputValueBuilder<MyInput>, got:\n{}", result));
        assert!(result.contains("final override fun build()".to_owned()), format!("Expected build() to be marked as final override, got:\n{}", result));
    }
}
