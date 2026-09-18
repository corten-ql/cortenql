// Draft only. Source core/shared/mapping/src/main/kotlin/viaduct/mapping/graphql/IR.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 10
pub struct IR {
    pub conv: Conv<Object, Object>,
}

impl IR {
    pub fn new() -> Self {
        Self { conv: Conv::identity() }
    }
}

pub trait IR_Value {

}

pub struct IR_Value_Boolean {
    pub value: Boolean,
}

impl IR_Value_Boolean {
    pub fn new(value: Boolean) -> Self {
        Self { value }
    }
}

pub struct IR_Value_Number {
    pub value: Number,
    pub byte: i8,
    pub int: i32,
    pub short: i16,
    pub long: i64,
    pub big_integer: BigInteger,
    pub float: f32,
    pub double: f64,
    pub big_decimal: BigDecimal,
}

impl IR_Value_Number {
    pub fn new(value: Number) -> Self {
        Self { value, byte: todo!("derive property at Kotlin line 35"), int: todo!("derive property at Kotlin line 38"), short: todo!("derive property at Kotlin line 41"), long: todo!("derive property at Kotlin line 44"), big_integer: todo!("derive property at Kotlin line 47"), float: todo!("derive property at Kotlin line 51"), double: todo!("derive property at Kotlin line 54"), big_decimal: todo!("derive property at Kotlin line 57") }
    }
}

pub struct IR_Value_String {
    pub value: String,
}

impl IR_Value_String {
    pub fn new(value: String) -> Self {
        Self { value }
    }
}

pub struct IR_Value_List {
    pub value: List<Value>,
}

impl IR_Value_List {
    pub fn new(value: List<Value>) -> Self {
        Self { value }
    }
}

pub struct IR_Value_Time {
    pub value: TemporalAccessor,
    pub instant: Instant,
    pub local_date: LocalDate,
    pub offset_time: OffsetTime,
}

impl IR_Value_Time {
    pub fn new(value: TemporalAccessor) -> Self {
        Self { value, instant: todo!("derive property at Kotlin line 79"), local_date: todo!("derive property at Kotlin line 82"), offset_time: todo!("derive property at Kotlin line 85") }
    }
}

pub struct IR_Value_Null {

}

impl IR_Value_Null {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn to_string(&self) -> String { "NULL".to_owned() }
}

#[derive(Debug, Clone, PartialEq)]
pub struct IR_Value_Object {
    pub name: String,
    pub fields: HashMap<String, Value>,
}

impl IR_Value_Object {
    pub fn new(name: String, fields: HashMap<String, Value>) -> Self {
        Self { name, fields }
    }
}
