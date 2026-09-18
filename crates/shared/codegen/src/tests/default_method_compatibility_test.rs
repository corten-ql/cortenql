// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/DefaultMethodCompatibilityTest.kt
use std::collections::{HashMap, HashSet};
use crate::names::JavaBinaryName;
use crate::names::JavaIdName;
use crate::common_utils::Km;
use crate::names::KmName;

// Kotlin line 26
pub trait CompatibilityDefaults {
    fn greet(&self, name: String) -> String { format!("hello {}", name) }
}

// Kotlin line 30
pub trait CompatibilityChildDefaults {
    fn greet(&self, name: String) -> String { format!("child {}", name) }
}

// Kotlin line 34
pub trait CompatibilityGenericDefaults<T> {
    fn echo(&self, value: T) -> T { value }
}

// Kotlin line 38
pub trait CompatibilityAbstractOverride {
    fn greet(&self, name: String) -> String;
}

// Kotlin line 42
pub trait CompatibilityRuntimeInterface {
    fn answer(&self) -> String { "compiled".to_owned() }
}

// Kotlin line 46
pub struct CompatibilityCompiledConsumer {

}

impl CompatibilityCompiledConsumer {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 48
pub trait CompatibilityRuntimeWithArgs {
    fn greet(&self, name: String) -> String { format!("compiled {}", name) }
}

// Kotlin line 52
pub struct CompatibilityCompiledCaller {

}

impl CompatibilityCompiledCaller {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn call(&self, receiver: CompatibilityRuntimeWithArgs) -> String { receiver.greet() }
}

// Kotlin line 56
pub struct DefaultMethodCompatibilityTest {

}

impl DefaultMethodCompatibilityTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn compiled_implementation_links_against_generated_interface(&self) {
        let builders = KmClassFilesBuilder::new();
        let generated_name = KmName::new("compatibility/runtime/RuntimeInterface".to_owned());
        builders.custom_class_builder(ClassKind::interface, generated_name).todo!("translate CallExpression at Kotlin line 61");
        let loader = builders.build_class_loader();
        let iface = loader.load_class(generated_name.as_java_binary_name.to_string());
        assert!(iface.get_method("answer".to_owned()).is_default);
        let helper = loader.load_class(todo!("translate StringTemplateExpression at Kotlin line 67"));
        assert_eq!("generated".to_owned(), helper.get_method("answer".to_owned(), iface).invoke(None, None));
        todo!("translate ForExpression at Kotlin line 69");
        let metadata = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 79");
        assert!(metadata.km_class.has_method_bodies_in_interface);
        assert!(metadata.km_class.is_compiled_in_compatibility_mode);
    }

    pub fn compiled_default_argument_call_links_against_generated_interface(&self) {
        let builders = KmClassFilesBuilder::new();
        let generated_name = KmName::new("compatibility/runtime/RuntimeWithArgs".to_owned());
        builders.custom_class_builder(ClassKind::interface, generated_name).todo!("translate CallExpression at Kotlin line 88");
        builders.custom_class_builder(ClassKind::class, KmName::new("compatibility/RuntimeWithArgs".to_owned())).todo!("translate CallExpression at Kotlin line 104");
        let loader = builders.build_class_loader();
        let caller = loader.reload(todo!("translate ClassLiteralExpression at Kotlin line 109").java, todo!("translate ClassLiteralExpression at Kotlin line 109").java.name, generated_name.as_java_binary_name.to_string());
        let iface = loader.load_class(generated_name.as_java_binary_name.to_string());
        let instance = loader.load_class("compatibility.RuntimeWithArgs".to_owned()).get_declared_constructor().new_instance();
        assert_eq!("generated world".to_owned(), caller.get_method("call".to_owned(), iface).invoke(caller.get_declared_constructor().new_instance(), instance));
        todo!("translate ForExpression at Kotlin line 114");
    }

    pub fn void_defaults_and_primitive_default_arguments_support_both_entry_points(&self) {
        let builders = KmClassFilesBuilder::new();
        let name = KmName::new("compatibility/VoidDefaults".to_owned());
        builders.custom_class_builder(ClassKind::interface, name).todo!("translate CallExpression at Kotlin line 125");
        builders.custom_class_builder(ClassKind::class, KmName::new("compatibility/VoidImplementation".to_owned())).todo!("translate CallExpression at Kotlin line 141");
        let loader = builders.build_class_loader();
        let iface = loader.load_class("compatibility.VoidDefaults".to_owned());
        let instance = loader.load_class("compatibility.VoidImplementation".to_owned()).get_declared_constructor().new_instance();
        iface.get_method("accept".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 148").java_primitive_type).invoke(instance, 7);
        todo!("translate ForExpression at Kotlin line 149");
    }

    pub fn generated_implementation_inherits_default_body_and_default_argument(&self) {
        let instance = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 157");
        assert_eq!("hello world".to_owned(), instance.greet());
        assert_eq!("hello supplied".to_owned(), instance.greet("supplied".to_owned()));
    }

    pub fn generated_implementation_uses_most_specific_override(&self) {
        let instance = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 164");
        assert_eq!("child world".to_owned(), instance.greet());
        assert_eq!("child supplied".to_owned(), instance.greet("supplied".to_owned()));
    }

    pub fn generated_implementation_inherits_specialized_generic_default(&self) {
        let instance = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 172");
        assert_eq!("value".to_owned(), instance.echo("value".to_owned()));
    }

    pub fn generated_override_takes_precedence_over_interface_default(&self) {
        let builders = KmClassFilesBuilder::new();
        builders.custom_class_builder(ClassKind::class, KmName::new("compatibility/OverrideDefaults".to_owned())).todo!("translate CallExpression at Kotlin line 184");
        let instance = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 203");
        assert_eq!("override".to_owned(), instance.echo("value".to_owned()));
    }

    pub fn abstract_override_does_not_silently_inherit_removed_default(&self) {
        let instance = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 210");
        todo!("translate CallExpression at Kotlin line 211");
    }

    fn implementation(&self, name: String, supertype: KmType) -> KotlinAny {
        let builders = KmClassFilesBuilder::new();
        builders.custom_class_builder(ClassKind::class, KmName::new(format!("compatibility/{}", name))).todo!("translate CallExpression at Kotlin line 219");
        return builders.load_class(JavaBinaryName::new(format!("compatibility.{}", name))).get_declared_constructor().new_instance();
    }

    fn reload(&self, type_: Class<KotlinAny>, original_interface: String, generated_interface: String, inherit_native_body: bool) -> Class<KotlinAny> {
        let original_bytes = todo!("translate PostfixExpression at Kotlin line 233").todo!("translate CallExpression at Kotlin line 233");
        let relocated = ClassPool::new(false)::make_class(ByteArrayInputStream::new(original_bytes));
        relocated.replace_class_name(original_interface, generated_interface);
        relocated.replace_class_name(format!("{}\{}", original_interface, default_impls), format!("{}\{}", generated_interface, default_impls));
        if inherit_native_body {
            relocated.declared_methods.todo!("translate CallExpression at Kotlin line 239");
        };
        let bytes = relocated.to_bytecode();
        return todo!("translate ObjectLiteralExpression at Kotlin line 242").load_copy();
    }
}
