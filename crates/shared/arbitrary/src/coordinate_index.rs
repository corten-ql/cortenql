// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/CoordinateIndex.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 6
pub trait CoordinateIndex {
    fn comparator(&self) -> Comparator<TypeOrFieldCoordinate> { IndexComparator::new(self) }
    fn index(&self, coord: TypeOrFieldCoordinate) -> i32;
    fn before(&self, coord: TypeOrFieldCoordinate) -> HashSet<TypeOrFieldCoordinate>;
    fn after(&self, coord: TypeOrFieldCoordinate) -> HashSet<TypeOrFieldCoordinate>;
}

pub struct CoordinateIndex_Impl {
    pub index: Vec<TypeOrFieldCoordinate>,
    pub map: HashMap<TypeOrFieldCoordinate, i32>,
}

impl CoordinateIndex_Impl {
    pub fn new(index: Vec<TypeOrFieldCoordinate>, map: HashMap<TypeOrFieldCoordinate, i32>) -> Self {
        Self { index, map }
    }

    pub fn index(&self, coord: TypeOrFieldCoordinate) -> i32 { require_not_null(self.map[coord]) }

    pub fn before(&self, coord: TypeOrFieldCoordinate) -> HashSet<TypeOrFieldCoordinate> {
        let i = index(coord);
        return self.index.sub_list(0, i).to_set();
    }

    pub fn after(&self, coord: TypeOrFieldCoordinate) -> HashSet<TypeOrFieldCoordinate> {
        let i = index(coord);
        return self.index.sub_list(i + 1, self.index.len()).to_set();
    }
}

pub struct CoordinateIndex_IndexComparator {
    pub index: CoordinateIndex,
}

impl CoordinateIndex_IndexComparator {
    pub fn new(index: CoordinateIndex) -> Self {
        Self { index }
    }

    pub fn compare(&self, o1: TypeOrFieldCoordinate, o2: TypeOrFieldCoordinate) -> i32 { self.index.index(o1).compare_to(self.index.index(o2)) }
}

pub struct CoordinateIndex_Companion {

}

impl CoordinateIndex_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, schema: EngineSchema, rs: RandomSource) -> CoordinateIndex {
        let index = todo!("translate CallExpression at Kotlin line 57");
        let random_index = index.shuffled(rs.random);
        let map = random_index.with_index().todo!("translate CallExpression at Kotlin line 63");
        return Impl::new(random_index, map);
    }
}
