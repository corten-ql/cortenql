// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/EnumGenTest.kt
use std::collections::{HashMap, HashSet};
use crate::names::KmName;

// Kotlin line 12
pub struct EnumGenTest {

}

impl EnumGenTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_enum(&self) {
        assert_eq!("SUNNY".to_owned(), weather_type_class.get_method("valueOf".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 17").java).invoke(None, "SUNNY".to_owned()).to_string());
        assert_eq!("CLOUDY".to_owned(), weather_type_class.get_method("valueOf".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 21").java).invoke(None, "CLOUDY".to_owned()).to_string());
        assert_eq!(vec!["CLOUDY".to_owned(), "SUNNY".to_owned(), "THUNDER_STORM".to_owned()], (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 25")).todo!("translate CallExpression at Kotlin line 25"));
    }

    pub fn test_java_keyword_enum_values(&self) {
        let values = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 31")).todo!("translate CallExpression at Kotlin line 31");
        assert_eq!(vec![todo!("translate BinaryExpression at Kotlin line 33"), todo!("translate BinaryExpression at Kotlin line 33"), todo!("translate BinaryExpression at Kotlin line 33"), todo!("translate BinaryExpression at Kotlin line 33")], values.todo!("translate CallExpression at Kotlin line 34"));
        assert_eq!("if".to_owned(), keyword_type_class.get_method("valueOf".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 38").java).invoke(None, "if".to_owned()).to_string());
    }

    pub fn test_enum_with_no_values(&self) {
        assert_eq!(vec![], (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 46")).to_list());
    }

    pub fn test_invalid_value_of(&self) {
        let exception = assert_throws(todo!("translate ClassLiteralExpression at Kotlin line 54").java, todo!("translate CallExpression at Kotlin line 55"));
        let target_exception = exception.target_exception;
        assert!(todo!("translate IsExpression at Kotlin line 60"));
        assert_eq!("No enum constant WeatherType.CHANCE_OF_MEATBALLS".to_owned(), target_exception.message);
    }
}

pub struct EnumGenTest_Companion {
    class_name: String,
    keyword_class_name: String,
    empty_class_name: String,
    weather_type_class: Class<KotlinAny>,
    keyword_type_class: Class<KotlinAny>,
    empty_type_class: Class<KotlinAny>,
}

impl EnumGenTest_Companion {
    pub fn new() -> Self {
        Self { class_name: "WeatherType".to_owned(), keyword_class_name: "KeywordEnum".to_owned(), empty_class_name: "EmptyEnum".to_owned(), weather_type_class: todo!("derive property at Kotlin line 71"), keyword_type_class: todo!("derive property at Kotlin line 72"), empty_type_class: todo!("derive property at Kotlin line 73") }
    }

    pub fn setup(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.enum_class_builder(KmName::new(self.class_name), vec!["CLOUDY".to_owned(), "SUNNY".to_owned(), "THUNDER_STORM".to_owned()]);
        km_ctx.enum_class_builder(KmName::new(self.keyword_class_name), vec!["class".to_owned(), "if".to_owned(), "new".to_owned(), "SUNNY".to_owned()]);
        km_ctx.enum_class_builder(KmName::new(self.empty_class_name), vec![]);
        let class_loader = km_ctx.build_class_loader();
        self.weather_type_class = class_loader.load_class(self.class_name);
        self.keyword_type_class = class_loader.load_class(self.keyword_class_name);
        self.empty_type_class = class_loader.load_class(self.empty_class_name);
    }
}
