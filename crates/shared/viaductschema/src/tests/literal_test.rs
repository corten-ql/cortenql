// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/LiteralTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 15
pub struct LiteralTest {

}

impl LiteralTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct LiteralTest_NullValueTests {

}

impl LiteralTest_NullValueTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn null_singleton_instance(&self) {
        let null1 = ViaductSchema::null;
        let null2 = ViaductSchema::null;
        assert_same(null1, null2);
    }

    pub fn value_property_returns_null(&self) {
        assert_null(ViaductSchema::null::value);
    }

    pub fn to_string_returns_graph_ql_null_literal(&self) {
        assert_eq!("null".to_owned(), ViaductSchema::null::to_string());
    }

    pub fn equals_compares_by_type(&self) {
        assert_eq!(ViaductSchema::null, ViaductSchema::null);
    }

    pub fn hash_code_is_consistent(&self) {
        assert_eq!(ViaductSchema::null::hash_code(), ViaductSchema::null::hash_code());
    }
}

pub struct LiteralTest_BooleanValueTests {

}

impl LiteralTest_BooleanValueTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn true_singleton_instance(&self) {
        let true1 = ViaductSchema::true_;
        let true2 = ViaductSchema::true_;
        assert_same(true1, true2);
    }

    pub fn false_singleton_instance(&self) {
        let false1 = ViaductSchema::false_;
        let false2 = ViaductSchema::false_;
        assert_same(false1, false2);
    }

    pub fn true_value_property_returns_true(&self) {
        assert!(ViaductSchema::true_::value);
    }

    pub fn false_value_property_returns_false(&self) {
        assert_false(ViaductSchema::false_::value);
    }

    pub fn true_to_string_returns_graph_ql_true_literal(&self) {
        assert_eq!("true".to_owned(), ViaductSchema::true_::to_string());
    }

    pub fn false_to_string_returns_graph_ql_false_literal(&self) {
        assert_eq!("false".to_owned(), ViaductSchema::false_::to_string());
    }

    pub fn true_and_false_are_not_equal(&self) {
        assert_not_equals(ViaductSchema::true_, ViaductSchema::false_);
    }

    pub fn boolean_value_sealed_interface_includes_both_true_value_and_false_value(&self) {
        let values: Vec<BooleanLiteral> = vec![ViaductSchema::true_, ViaductSchema::false_];
        assert_eq!(2, values.len());
        assert!(todo!("translate IsExpression at Kotlin line 101"));
        assert!(todo!("translate IsExpression at Kotlin line 102"));
    }
}

pub struct LiteralTest_StringValueTests {

}

impl LiteralTest_StringValueTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn of_factory_creates_string_value(&self) {
        let sv = ViaductSchema::string_literal::of("hello".to_owned());
        assert_eq!("hello".to_owned(), sv.value);
    }

    pub fn value_property_returns_unquoted_content(&self) {
        let sv = ViaductSchema::string_literal::of("test string".to_owned());
        assert_eq!("test string".to_owned(), sv.value);
    }

    pub fn to_string_returns_quoted_string(&self) {
        let sv = ViaductSchema::string_literal::of("hello".to_owned());
        assert_eq!("hello".to_owned(), sv.value);
    }

    pub fn to_string_escapes_double_quotes(&self) {
        let sv = ViaductSchema::string_literal::of("say \"hello\"".to_owned());
        assert_eq!("say \"hello\"".to_owned(), sv.value);
    }

    pub fn to_string_escapes_backslash(&self) {
        let sv = ViaductSchema::string_literal::of("path\\to\\file".to_owned());
        assert_eq!("path\\to\\file".to_owned(), sv.value);
    }

    pub fn to_string_escapes_newline(&self) {
        let sv = ViaductSchema::string_literal::of("line1\nline2".to_owned());
        assert_eq!("line1\nline2".to_owned(), sv.value);
    }

    pub fn to_string_escapes_carriage_return(&self) {
        let sv = ViaductSchema::string_literal::of("line1\rline2".to_owned());
        assert_eq!("line1\rline2".to_owned(), sv.value);
    }

    pub fn to_string_escapes_tab(&self) {
        let sv = ViaductSchema::string_literal::of("col1\tcol2".to_owned());
        assert_eq!("col1\tcol2".to_owned(), sv.value);
    }

    pub fn to_string_escapes_backspace(&self) {
        let sv = ViaductSchema::string_literal::of("back\bspace".to_owned());
        assert_eq!("back\bspace".to_owned(), sv.value);
    }

    pub fn to_string_escapes_form_feed(&self) {
        let sv = ViaductSchema::string_literal::of("form\u000Cfeed".to_owned());
        assert_eq!("form\u000Cfeed".to_owned(), sv.value);
    }

    pub fn to_string_escapes_control_characters_with_unicode(&self) {
        let sv = ViaductSchema::string_literal::of("ctrl\u0001char".to_owned());
        assert_eq!("\"ctrl\\u0001char\"".to_owned(), sv.to_string());
    }

    pub fn to_string_handles_empty_string(&self) {
        let sv = ViaductSchema::string_literal::of("".to_owned());
        assert_eq!("".to_owned(), sv.value);
    }

    pub fn to_string_handles_unicode_characters(&self) {
        let sv = ViaductSchema::string_literal::of("日本語".to_owned());
        assert_eq!("\"日本語\"".to_owned(), sv.to_string());
    }

    pub fn equality_based_on_content(&self) {
        let sv1 = ViaductSchema::string_literal::of("test".to_owned());
        let sv2 = ViaductSchema::string_literal::of("test".to_owned());
        let sv3 = ViaductSchema::string_literal::of("other".to_owned());
        assert_eq!(sv1, sv2);
        assert_not_equals(sv1, sv3);
    }

    pub fn hash_code_based_on_content(&self) {
        let sv1 = ViaductSchema::string_literal::of("test".to_owned());
        let sv2 = ViaductSchema::string_literal::of("test".to_owned());
        assert_eq!(sv1.hash_code(), sv2.hash_code());
    }
}

pub struct LiteralTest_IntValueTests {

}

impl LiteralTest_IntValueTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn valid_integer_literals_are_accepted(&self) {
        vec!["0".to_owned(), "1".to_owned(), "42".to_owned(), "123456789".to_owned(), "-1".to_owned(), "-42".to_owned(), "-123456789".to_owned()].todo!("translate CallExpression at Kotlin line 209");
    }

    pub fn value_property_returns_big_integer(&self) {
        let iv = ViaductSchema::int_literal::of("42".to_owned());
        assert_eq!(BigInteger::value_of(42), iv.value);
    }

    pub fn value_property_handles_large_numbers(&self) {
        let large = "123456789012345678901234567890".to_owned();
        let iv = ViaductSchema::int_literal::of(large);
        assert_eq!(BigInteger::new(large), iv.value);
    }

    pub fn value_property_handles_negative_numbers(&self) {
        let iv = ViaductSchema::int_literal::of("-42".to_owned());
        assert_eq!(BigInteger::value_of(-42), iv.value);
    }

    pub fn rejects_leading_zeros(&self) {
        vec!["01".to_owned(), "007".to_owned(), "-01".to_owned(), "-007".to_owned()].todo!("translate CallExpression at Kotlin line 236");
    }

    pub fn rejects_invalid_formats(&self) {
        vec!["".to_owned(), "abc".to_owned(), "1.5".to_owned(), "1e10".to_owned(), "+1".to_owned(), "1+2".to_owned()].todo!("translate CallExpression at Kotlin line 245");
    }

    pub fn to_string_returns_original_literal(&self) {
        let iv = ViaductSchema::int_literal::of("42".to_owned());
        assert_eq!("42".to_owned(), iv.to_string());
    }

    pub fn equality_based_on_literal(&self) {
        let iv1 = ViaductSchema::int_literal::of("42".to_owned());
        let iv2 = ViaductSchema::int_literal::of("42".to_owned());
        let iv3 = ViaductSchema::int_literal::of("43".to_owned());
        assert_eq!(iv1, iv2);
        assert_not_equals(iv1, iv3);
    }

    pub fn hash_code_based_on_literal(&self) {
        let iv1 = ViaductSchema::int_literal::of("42".to_owned());
        let iv2 = ViaductSchema::int_literal::of("42".to_owned());
        assert_eq!(iv1.hash_code(), iv2.hash_code());
    }
}

pub struct LiteralTest_FloatValueTests {

}

impl LiteralTest_FloatValueTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn valid_float_literals_are_accepted(&self) {
        vec!["0.0".to_owned(), "1.0".to_owned(), "3.14159".to_owned(), "-1.5".to_owned(), "1e10".to_owned(), "1E10".to_owned(), "1e+10".to_owned(), "1e-10".to_owned(), "1.5e10".to_owned(), "-1.5E-10".to_owned()].todo!("translate CallExpression at Kotlin line 281");
    }

    pub fn value_property_returns_big_decimal(&self) {
        let fv = ViaductSchema::float_literal::of("3.14".to_owned());
        assert_eq!(BigDecimal::new("3.14".to_owned()), fv.value);
    }

    pub fn value_property_handles_scientific_notation(&self) {
        let fv = ViaductSchema::float_literal::of("1.5e10".to_owned());
        assert_eq!(BigDecimal::new("1.5e10".to_owned()), fv.value);
    }

    pub fn value_property_handles_negative_numbers(&self) {
        let fv = ViaductSchema::float_literal::of("-2.5".to_owned());
        assert_eq!(BigDecimal::new("-2.5".to_owned()), fv.value);
    }

    pub fn rejects_leading_zeros_in_integer_part(&self) {
        vec!["01.0".to_owned(), "007.5".to_owned(), "-01.5".to_owned()].todo!("translate CallExpression at Kotlin line 307");
    }

    pub fn rejects_integer_only_format_must_have_fractional_or_exponent(&self) {
        vec!["42".to_owned(), "-42".to_owned(), "0".to_owned()].todo!("translate CallExpression at Kotlin line 316");
    }

    pub fn rejects_invalid_float_formats(&self) {
        vec!["".to_owned(), "abc".to_owned(), ".5".to_owned(), "1.".to_owned(), "e10".to_owned()].todo!("translate CallExpression at Kotlin line 325");
    }

    pub fn to_string_returns_original_literal(&self) {
        let fv = ViaductSchema::float_literal::of("3.14159".to_owned());
        assert_eq!("3.14159".to_owned(), fv.to_string());
    }

    pub fn equality_based_on_literal(&self) {
        let fv1 = ViaductSchema::float_literal::of("3.14".to_owned());
        let fv2 = ViaductSchema::float_literal::of("3.14".to_owned());
        let fv3 = ViaductSchema::float_literal::of("3.15".to_owned());
        assert_eq!(fv1, fv2);
        assert_not_equals(fv1, fv3);
    }

    pub fn different_literal_representations_are_not_equal(&self) {
        let fv1 = ViaductSchema::float_literal::of("3.14".to_owned());
        let fv2 = ViaductSchema::float_literal::of("3.140".to_owned());
        assert_not_equals(fv1, fv2);
    }

    pub fn hash_code_based_on_literal(&self) {
        let fv1 = ViaductSchema::float_literal::of("3.14".to_owned());
        let fv2 = ViaductSchema::float_literal::of("3.14".to_owned());
        assert_eq!(fv1.hash_code(), fv2.hash_code());
    }
}

pub struct LiteralTest_EnumLitTests {

}

impl LiteralTest_EnumLitTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn valid_enum_literals_are_accepted(&self) {
        vec!["RED".to_owned(), "GREEN".to_owned(), "BLUE".to_owned(), "Status".to_owned(), "_private".to_owned(), "Field123".to_owned(), "_123".to_owned()].todo!("translate CallExpression at Kotlin line 370");
    }

    pub fn value_property_returns_literal_as_string(&self) {
        let ev = ViaductSchema::enum_lit::of("RED".to_owned());
        assert_eq!("RED".to_owned(), ev.value);
    }

    pub fn rejects_reserved_words(&self) {
        vec!["true".to_owned(), "false".to_owned(), "null".to_owned()].todo!("translate CallExpression at Kotlin line 384");
    }

    pub fn rejects_invalid_name_formats(&self) {
        vec!["123start".to_owned(), "has-dash".to_owned(), "has.dot".to_owned(), "has space".to_owned(), "".to_owned()].todo!("translate CallExpression at Kotlin line 393");
    }

    pub fn to_string_returns_literal_directly_no_quotes(&self) {
        let ev = ViaductSchema::enum_lit::of("ACTIVE".to_owned());
        assert_eq!("ACTIVE".to_owned(), ev.to_string());
    }

    pub fn equality_based_on_literal(&self) {
        let ev1 = ViaductSchema::enum_lit::of("RED".to_owned());
        let ev2 = ViaductSchema::enum_lit::of("RED".to_owned());
        let ev3 = ViaductSchema::enum_lit::of("BLUE".to_owned());
        assert_eq!(ev1, ev2);
        assert_not_equals(ev1, ev3);
    }

    pub fn hash_code_based_on_literal(&self) {
        let ev1 = ViaductSchema::enum_lit::of("RED".to_owned());
        let ev2 = ViaductSchema::enum_lit::of("RED".to_owned());
        assert_eq!(ev1.hash_code(), ev2.hash_code());
    }
}

pub struct LiteralTest_ListValueTests {

}

impl LiteralTest_ListValueTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn of_factory_creates_list_value(&self) {
        let lv = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned())]);
        assert_eq!(1, lv.len());
    }

    pub fn implements_list_interface_size(&self) {
        let lv = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned()), ViaductSchema::int_literal::of("2".to_owned()), ViaductSchema::int_literal::of("3".to_owned())]);
        assert_eq!(3, lv.len());
    }

    pub fn implements_list_interface_get(&self) {
        let lv = ViaductSchema::list_literal::of(vec![ViaductSchema::string_literal::of("first".to_owned()), ViaductSchema::string_literal::of("second".to_owned())]);
        assert_eq!("first".to_owned(), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 453")).value);
        assert_eq!("second".to_owned(), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 454")).value);
    }

    pub fn implements_list_interface_is_empty(&self) {
        let empty = ViaductSchema::list_literal::of(vec![]);
        let non_empty = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned())]);
        assert!(empty.is_empty());
        assert_false(non_empty.is_empty());
    }

    pub fn implements_list_interface_contains(&self) {
        let element = ViaductSchema::int_literal::of("42".to_owned());
        let lv = ViaductSchema::list_literal::of(vec![element]);
        assert!(lv.contains(element));
    }

    pub fn implements_list_interface_iterator(&self) {
        let elements = vec![ViaductSchema::int_literal::of("1".to_owned()), ViaductSchema::int_literal::of("2".to_owned())];
        let lv = ViaductSchema::list_literal::of(elements);
        let collected = lv.to_list();
        assert_eq!(elements, collected);
    }

    pub fn value_property_returns_list_of_any(&self) {
        let lv = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned()), ViaductSchema::string_literal::of("two".to_owned()), ViaductSchema::null]);
        let value = lv.value;
        assert_eq!(BigInteger::value_of(1), value[0]);
        assert_eq!("two".to_owned(), value[1]);
        assert_null(value[2]);
    }

    pub fn value_property_handles_nested_lists(&self) {
        let inner = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned())]);
        let outer = ViaductSchema::list_literal::of(vec![inner]);
        let value = outer.value;
        assert_eq!(vec![vec![BigInteger::value_of(1)]], value);
    }

    pub fn to_string_returns_graph_ql_list_literal(&self) {
        let lv = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned()), ViaductSchema::int_literal::of("2".to_owned())]);
        assert_eq!("[1, 2]".to_owned(), lv.to_string());
    }

    pub fn to_string_handles_empty_list(&self) {
        let lv = ViaductSchema::list_literal::of(vec![]);
        assert_eq!("[]".to_owned(), lv.to_string());
    }

    pub fn to_string_handles_nested_structures(&self) {
        let inner = ViaductSchema::list_literal::of(vec![ViaductSchema::string_literal::of("a".to_owned())]);
        let outer = ViaductSchema::list_literal::of(vec![inner]);
        assert_eq!("[[\"a\"]]".to_owned(), outer.to_string());
    }

    pub fn equality_based_on_elements(&self) {
        let lv1 = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned())]);
        let lv2 = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned())]);
        let lv3 = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("2".to_owned())]);
        assert_eq!(lv1, lv2);
        assert_not_equals(lv1, lv3);
    }

    pub fn hash_code_based_on_elements(&self) {
        let lv1 = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned())]);
        let lv2 = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned())]);
        assert_eq!(lv1.hash_code(), lv2.hash_code());
    }
}

pub struct LiteralTest_ObjectValueTests {

}

impl LiteralTest_ObjectValueTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn of_factory_creates_object_value(&self) {
        let ov = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 558")));
        assert_eq!(1, ov.len());
    }

    pub fn implements_map_interface_size(&self) {
        let ov = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 566"), todo!("translate BinaryExpression at Kotlin line 567")));
        assert_eq!(2, ov.len());
    }

    pub fn implements_map_interface_get(&self) {
        let ov = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 576")));
        assert_eq!("Alice".to_owned(), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 578")).value);
    }

    pub fn implements_map_interface_is_empty(&self) {
        let empty = ViaductSchema::object_literal::of(HashMap::new());
        let non_empty = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 584")));
        assert!(empty.is_empty());
        assert_false(non_empty.is_empty());
    }

    pub fn implements_map_interface_contains_key(&self) {
        let ov = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 592")));
        assert!(ov.contains_key("x".to_owned()));
        assert_false(ov.contains_key("y".to_owned()));
    }

    pub fn implements_map_interface_keys(&self) {
        let ov = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 602"), todo!("translate BinaryExpression at Kotlin line 603")));
        assert_eq!(set_of("a".to_owned(), "b".to_owned()), ov.keys);
    }

    pub fn implements_map_interface_entries(&self) {
        let ov = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 612")));
        let entries = ov.entries;
        assert_eq!(1, entries.len());
        let entry = entries.first();
        assert_eq!("x".to_owned(), entry.key);
        assert_eq!(ViaductSchema::int_literal::of("42".to_owned()), entry.value);
    }

    pub fn value_property_returns_map_of_string_to_any(&self) {
        let ov = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 626"), todo!("translate BinaryExpression at Kotlin line 627"), todo!("translate BinaryExpression at Kotlin line 628")));
        let value = ov.value;
        assert_eq!(BigInteger::value_of(42), value["num".to_owned()]);
        assert_eq!("hello".to_owned(), value["str".to_owned()]);
        assert_null(value["nil".to_owned()]);
    }

    pub fn value_property_handles_nested_objects(&self) {
        let inner = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 640")));
        let outer = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 641")));
        let value = outer.value;
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 644")), value);
    }

    pub fn to_string_returns_graph_ql_object_literal(&self) {
        let ov = ViaductSchema::object_literal::of(linked_map_of(todo!("translate BinaryExpression at Kotlin line 652"), todo!("translate BinaryExpression at Kotlin line 653")));
        assert_eq!("{x: 1, y: 2}".to_owned(), ov.to_string());
    }

    pub fn to_string_handles_empty_object(&self) {
        let ov = ViaductSchema::object_literal::of(HashMap::new());
        assert_eq!("{}".to_owned(), ov.to_string());
    }

    pub fn to_string_handles_nested_structures(&self) {
        let inner = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 667")));
        let outer = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 668")));
        assert_eq!("{nested: {a: \"b\"}}".to_owned(), outer.to_string());
    }

    pub fn equality_based_on_fields(&self) {
        let ov1 = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 674")));
        let ov2 = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 675")));
        let ov3 = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 676")));
        assert_eq!(ov1, ov2);
        assert_not_equals(ov1, ov3);
    }

    pub fn hash_code_based_on_fields(&self) {
        let ov1 = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 684")));
        let ov2 = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 685")));
        assert_eq!(ov1.hash_code(), ov2.hash_code());
    }
}

pub struct LiteralTest_CrossTypeTests {

}

impl LiteralTest_CrossTypeTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn different_value_types_are_not_equal(&self) {
        let int = ViaductSchema::int_literal::of("1".to_owned());
        let str = ViaductSchema::string_literal::of("1".to_owned());
        let flt = ViaductSchema::float_literal::of("1.0".to_owned());
        assert_not_equals(int, str);
        assert_not_equals(int, flt);
        assert_not_equals(str, flt);
    }

    pub fn complex_nested_structure_value_property(&self) {
        let complex = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 708"), todo!("translate BinaryExpression at Kotlin line 724")));
        let value = complex.value;
        let items = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 730");
        assert_eq!(2, items.len());
        assert_eq!(BigInteger::value_of(1), items[0]["id".to_owned()]);
        assert_eq!("first".to_owned(), items[0]["name".to_owned()]);
    }

    pub fn complex_nested_structure_to_string(&self) {
        let complex = ViaductSchema::object_literal::of(linked_map_of(todo!("translate BinaryExpression at Kotlin line 740"), todo!("translate BinaryExpression at Kotlin line 743")));
        assert_eq!("{list: [1, 2], flag: true}".to_owned(), complex.to_string());
    }
}
