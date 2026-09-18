// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/KmUtilsTest.kt
use std::collections::{HashMap, HashSet};
use crate::names::JavaBinaryName;
use crate::common_utils::Km;
use crate::names::KmName;

// Kotlin line 19
pub struct KmUtilsTest {

}

impl KmUtilsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn given_an_km_type_that_can_t_be_the_input_type_for_another_km_type_then_is_input_type_for_should_return_non_null(&self) {
        let km_int = Km::int::as_type();
        let km_string = Km::string::as_type();
        let km_list_int = km_list_of_type(km_int);
        let km_list_string = km_list_of_type(km_string);
        let km_list_star = Km::list::as_type()::todo!("translate CallExpression at Kotlin line 27");
        let km_int_alias = KmType::new()::todo!("translate CallExpression at Kotlin line 31");
        let km_param = KmType::new()::todo!("translate CallExpression at Kotlin line 32");
        todo!("translate BinaryExpression at Kotlin line 33");
        todo!("translate BinaryExpression at Kotlin line 34");
        todo!("translate BinaryExpression at Kotlin line 35");
        todo!("translate BinaryExpression at Kotlin line 36");
        todo!("translate BinaryExpression at Kotlin line 37");
        todo!("translate BinaryExpression at Kotlin line 38");
        todo!("translate BinaryExpression at Kotlin line 39");
        todo!("translate BinaryExpression at Kotlin line 40");
    }

    pub fn is_input_type_for_multiple_type_arguments(&self) {
        todo!("translate NamedFunction at Kotlin line 45");
        let map_int_int = mk_map_type(Km::int::as_type(), Km::int::as_type());
        let map_str_int = mk_map_type(Km::string::as_type(), Km::int::as_type());
        map_int_int.is_input_type_for(map_int_int).should_be_null();
        todo!("translate BinaryExpression at Kotlin line 58");
        todo!("translate BinaryExpression at Kotlin line 59");
    }

    pub fn test_getter_name(&self) {
        assert_eq!("isDone".to_owned(), getter_name("isDone".to_owned()));
        assert_eq!("is360Degrees".to_owned(), getter_name("is360Degrees".to_owned()));
        assert_eq!("getIsdone".to_owned(), getter_name("isdone".to_owned()));
        assert_eq!("getIssue".to_owned(), getter_name("issue".to_owned()));
    }

    pub fn test_setter_name(&self) {
        assert_eq!("setDone".to_owned(), setter_name("isDone".to_owned()));
        assert_eq!("set360Degrees".to_owned(), setter_name("is360Degrees".to_owned()));
        assert_eq!("setIsdone".to_owned(), setter_name("isdone".to_owned()));
        assert_eq!("setIssue".to_owned(), setter_name("issue".to_owned()));
    }

    pub fn test_boxing_expression(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::class, KmName::new("BoxingExpressionTest".to_owned())).todo!("translate CallExpression at Kotlin line 107");
        let c = km_ctx.load_class(JavaBinaryName::new("BoxingExpressionTest".to_owned()));
        let i = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 121");
        assert(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 122"));
        assert_eq!(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 123"), 8);
        assert_eq!(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 124"), 'c');
        assert_eq!(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 125"), 5.1);
        assert_eq!(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 126"), 5.9f);
        assert_eq!(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 127"), 2);
        assert_eq!(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 128"), 3i64);
        assert_eq!(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 129"), 4);
        assert_eq!(i.already_object("tralala".to_owned()), "tralala".to_owned());
    }

    fn add_box_fun(&self, name: String, param_type: KmType) {
        add_fun(name, Km::any::as_type(), vec![KmValueParameter::new("a".to_owned())::todo!("translate CallExpression at Kotlin line 141")], todo!("translate StringTemplateExpression at Kotlin line 145"));
    }

    pub fn test_cast_object_expression(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::class, KmName::new("CastObjectExpressionTest".to_owned())).todo!("translate CallExpression at Kotlin line 172");
        let c = km_ctx.load_class(JavaBinaryName::new("CastObjectExpressionTest".to_owned()));
        let i = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 186");
        assert(i.cast_boolean(true));
        assert_eq!(i.cast_byte(8.to_byte()), 8);
        assert_eq!(i.cast_char('c'), 'c');
        assert_eq!(i.cast_double(5.1), 5.1);
        assert_eq!(i.cast_float(5.9f), 5.9f);
        assert_eq!(i.cast_int(2), 2);
        assert_eq!(i.cast_long(3i64), 3);
        assert_eq!(i.cast_short(4.to_short()), 4);
        assert_eq!(i.cast_non_primitive("tralala".to_owned()), "tralala".to_owned());
    }

    fn add_cast_fun(&self, name: String, return_type: KmType) {
        add_fun(name, return_type, vec![KmValueParameter::new("a".to_owned())::todo!("translate CallExpression at Kotlin line 207")], todo!("translate StringTemplateExpression at Kotlin line 211"));
    }

    pub fn test_km_to_jvm_boxed_java_name(&self) {
        assert_eq!("java.lang.Object".to_owned(), Km::any::as_type()::boxed_java_name()::to_string());
        assert_eq!("java.lang.Boolean".to_owned(), Km::boolean::as_type()::boxed_java_name()::to_string());
        assert_eq!("java.lang.Byte".to_owned(), Km::byte::as_type()::boxed_java_name()::to_string());
        assert_eq!("java.lang.Character".to_owned(), Km::char::as_type()::boxed_java_name()::to_string());
        assert_eq!("java.lang.Double".to_owned(), Km::double::as_type()::boxed_java_name()::to_string());
        assert_eq!("java.lang.Float".to_owned(), Km::float::as_type()::boxed_java_name()::to_string());
        assert_eq!("java.lang.Integer".to_owned(), Km::int::as_type()::boxed_java_name()::to_string());
        assert_eq!("java.util.List".to_owned(), Km::list::as_type()::boxed_java_name()::to_string());
        assert_eq!("java.lang.Long".to_owned(), Km::long::as_type()::boxed_java_name()::to_string());
        assert_eq!("java.util.Map".to_owned(), Km::map::as_type()::boxed_java_name()::to_string());
        assert_eq!("java.util.Map".to_owned(), Km::mutable_map::as_type()::boxed_java_name()::to_string());
        assert_eq!("java.lang.Short".to_owned(), Km::short::as_type()::boxed_java_name()::to_string());
        assert_eq!("java.lang.String".to_owned(), Km::string::as_type()::boxed_java_name()::to_string());
        assert_eq!("kotlin.Unit".to_owned(), Km::unit::as_type()::boxed_java_name()::to_string());
        assert_eq!("viaduct.api.grts.TestObject.NestedObject".to_owned(), KmName::new("viaduct/api/grts/TestObject.NestedObject".to_owned())::as_type()::boxed_java_name()::to_string());
        todo!("translate CallExpression at Kotlin line 319");
    }

    pub fn test_kotlin_type_string(&self) {
        assert_eq!("kotlin.Int".to_owned(), Km::int::as_type()::kotlin_type_string);
        assert_eq!("kotlin.Int?".to_owned(), Km::int::as_nullable_type()::kotlin_type_string);
        assert_eq!("kotlin.collections.List".to_owned(), Km::list::as_type()::kotlin_type_string);
        Km::list::as_type()::todo!("translate CallExpression at Kotlin line 333");
        Km::map::as_type()::todo!("translate CallExpression at Kotlin line 357");
    }
}

pub trait KmUtilsTest_BoxingExpressionTestInterface {
    fn box_boolean(&self, b: bool) -> KotlinAny;
    fn box_byte(&self, b: i8) -> KotlinAny;
    fn box_char(&self, c: char) -> KotlinAny;
    fn box_double(&self, d: f64) -> KotlinAny;
    fn box_float(&self, f: f32) -> KotlinAny;
    fn box_int(&self, i: i32) -> KotlinAny;
    fn box_long(&self, l: i64) -> KotlinAny;
    fn box_short(&self, s: i16) -> KotlinAny;
    fn already_object(&self, s: String) -> KotlinAny;
}

pub trait KmUtilsTest_CastObjectExpressionTestInterface {
    fn cast_boolean(&self, b: KotlinAny) -> bool;
    fn cast_byte(&self, b: KotlinAny) -> i8;
    fn cast_char(&self, c: KotlinAny) -> char;
    fn cast_double(&self, d: KotlinAny) -> f64;
    fn cast_float(&self, f: KotlinAny) -> f32;
    fn cast_int(&self, i: KotlinAny) -> i32;
    fn cast_long(&self, l: KotlinAny) -> i64;
    fn cast_short(&self, s: KotlinAny) -> i16;
    fn cast_non_primitive(&self, s: KotlinAny) -> String;
}
