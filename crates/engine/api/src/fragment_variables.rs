// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/fragment/FragmentVariables.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct FragmentVariables {
    pub inner_map: HashMap<String, FragmentVariable<KotlinAny>>,
}

impl FragmentVariables {
    pub fn new() -> Self {
        Self { inner_map: todo!("derive property at Kotlin line 28") }
    }

    pub fn get<T>(&self, var_name: String, default: Option<T>) -> FragmentVariable<Option<T>> {
        let value = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 47").unwrap_or_else(|| FragmentVariable::new(var_name, default));
        self.inner_map[var_name] = value;
        return value;
    }

    pub fn get_enum<E>(&self, var_name: String, default: Option<E>) -> FragmentVariable<Option<E>> {
        let retrieved_value_as_string = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 63").unwrap_or_else(|| FragmentVariable::new(var_name, todo!("translate SafeQualifiedExpression at Kotlin line 66")));
        let validated_value = retrieved_value_as_string.validate_enum();
        self.inner_map[var_name] = validated_value;
        return validated_value;
    }

    pub fn get_value<T>(&self, this_ref: Option<KotlinAny>, property: KProperty<KotlinAny>) -> FragmentVariable<Option<T>> {
        todo!("translate CallExpression at Kotlin line 80");
        return self[property.name];
    }

    pub fn as_map(&self) -> HashMap<String, Option<KotlinAny>> { self.inner_map.todo!("translate CallExpression at Kotlin line 87").to_map() }
}

pub struct FragmentVariables_Companion {
    pub empty: FragmentVariables,
}

impl FragmentVariables_Companion {
    pub fn new() -> Self {
        Self { empty: todo!("derive property at Kotlin line 96") }
    }

    pub fn from_map(&self, map: HashMap<String, Option<KotlinAny>>) -> Inferred { FragmentVariables::new(map) }

    pub fn from_variables(&self, vars: FragmentVariable<KotlinAny>) -> Inferred { FragmentVariables::new(vars.to_list()) }
}

// Kotlin line 101
pub struct FragmentVariable<T> {
    pub name: String,
    pub value: T,
}

impl<T> FragmentVariable<T> {
    pub fn new(name: String, value: T) -> Self {
        Self { name, value }
    }

    pub fn to_string(&self) -> String {
        return todo!("translate StringTemplateExpression at Kotlin line 108");
    }

    pub fn validate_enum<E>(&self) -> FragmentVariable<Option<E>> {
        self.value.unwrap_or_else(|| return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 113"));
        if todo!("translate IsExpression at Kotlin line 114") {
            return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 115");
        };
        let enum_val = enum_value_of(self.value.to_string());
        return FragmentVariable::new(self.name, enum_val);
    }
}
