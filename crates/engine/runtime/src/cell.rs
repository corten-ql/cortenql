// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/Cell.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct Cell {
    slots: AtomicReferenceArray<Option<KotlinAny>>,
}

impl Cell {
    pub fn new(slots: AtomicReferenceArray<Option<KotlinAny>>) -> Self {
        Self { slots }
    }

    pub async fn fetch(&self, slot_no: i32) -> Option<KotlinAny> {
        return get_value(slot_no).await_();
    }

    pub fn get_value(&self, slot_no: i32) -> Value<KotlinAny> {
        let result = maybe_initialize_slot(slot_no);
        return todo!("translate WhenExpression at Kotlin line 88");
    }

    fn maybe_initialize_slot(&self, slot_no: i32) -> Option<KotlinAny> {
        self.slots.assert_within_bounds(slot_no);
        self.slots.compare_and_set(slot_no, None, CompletableDeferred::new());
        return self.slots.get(slot_no);
    }

    pub fn compute_if_absent(&self, block: Box<dyn Fn(SlotSetter) -> ()>) -> Cell {
        compute(block);
        return self;
    }

    pub fn compute_if_unclaimed(&self, message: String, block: Box<dyn Fn(SlotSetter) -> ()>) -> Cell {
        todo!("translate CallExpression at Kotlin line 127");
        return self;
    }

    fn compute(&self, block: Box<dyn Fn(SlotSetter) -> ()>) -> bool {
        if self.slots.compare_and_set(self.slots.length() - 1, None, claimed) {
            let setter = SlotSetterImpl::new(self.slots);
            todo!("translate TryExpression at Kotlin line 140");
            setter.complete();
            return true;
        } else {
            return false;
        };
    }
}

pub struct Cell_Companion {
    pub max_slots: i32,
    claimed: Inferred,
}

impl Cell_Companion {
    pub fn new() -> Self {
        Self { max_slots: 32, claimed: Any::new() }
    }

    pub fn create(&self, slot_count: i32) -> Cell {
        if slot_count < 1 || slot_count > self.max_slots {
            todo!("map exception to Result at Kotlin line 55");
        };
        return Cell::new(AtomicReferenceArray::new(slot_count + 1));
    }

    pub fn create(&self, slot_count: i32, block: Box<dyn Fn(SlotSetter) -> ()>) -> Cell {
        return create(slot_count).todo!("translate CallExpression at Kotlin line 67");
    }
}

pub struct Cell_SlotSetterImpl {
    slots: AtomicReferenceArray<Option<KotlinAny>>,
    set_slots: i32,
    temp_slots: Inferred,
}

impl Cell_SlotSetterImpl {
    pub fn new(slots: AtomicReferenceArray<Option<KotlinAny>>) -> Self {
        Self { slots, set_slots: 0, temp_slots: array_of_nulls(slots.length() - 1) }
    }

    pub fn set(&self, slot_no: i32, value: Value<KotlinAny>) {
        self.slots.assert_within_bounds(slot_no);
        let my_bit = todo!("translate BinaryExpression at Kotlin line 176");
        if todo!("translate BinaryExpression at Kotlin line 177") != 0 {
            todo!("map exception to Result at Kotlin line 178");
        };
        self.set_slots = todo!("translate BinaryExpression at Kotlin line 180");
        self.temp_slots[slot_no] = value;
    }

    pub fn assert_all_slots_set(&self) {
        let mask = ((todo!("translate BinaryExpression at Kotlin line 185")) - 1).to_int();
        if (todo!("translate BinaryExpression at Kotlin line 186")) != mask {
            todo!("map exception to Result at Kotlin line 187");
        };
    }

    pub fn complete(&self) {
        todo!("translate ForExpression at Kotlin line 195");
    }

    pub fn complete_exceptionally(&self, t: KotlinError) {
        let value = Value::from_throwable(t);
        todo!("translate ForExpression at Kotlin line 206");
    }

    fn complete_slot(&self, slot_no: i32, value: Value<KotlinAny>) {
        if !self.slots.compare_and_set(slot_no, None, value) {
            (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 218")).complete(value);
        };
    }
}

// Kotlin line 224
pub trait SlotSetter {
    fn set(&self, slot_no: i32, value: Value<KotlinAny>);
}

// Kotlin line 244
fn assert_within_bounds(receiver: AtomicReferenceArray<Option<KotlinAny>>, slot_no: i32) {
    let size = self.length() - 1;
    if slot_no < 0 || slot_no >= size {
        todo!("map exception to Result at Kotlin line 247");
    };
}
