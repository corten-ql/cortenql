// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/BSchemaReader.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 7
pub fn read_b_schema(input: InputStream, read_descriptions: bool) -> SchemaWithData {
    return BInputStream::new(input, MAX_STRING_LEN)::todo!("translate CallExpression at Kotlin line 20");
}

// Kotlin line 54
pub struct IdentifiersDecoder {
    identifiers: IdentifierTable,
    pub indexed_defs: Vec<TopLevelDef>,
    pub directives: HashMap<String, Directive>,
    pub types: HashMap<String, TypeDef>,
}

impl IdentifiersDecoder {
    pub fn new(identifiers: IdentifierTable, indexed_defs: Vec<TopLevelDef>, directives: HashMap<String, Directive>, types: HashMap<String, TypeDef>) -> Self {
        Self { identifiers, indexed_defs, directives, types }
    }

    pub fn get(&self, index: i32) -> String { self.identifiers.key_at(todo!("translate BinaryExpression at Kotlin line 113")) }

    pub fn get_root_name(&self, idx: i32) -> Option<String> { if idx == UNDEFINED_ROOT_MARKER { None } else { get(idx) } }
}

pub struct IdentifiersDecoder_Companion {

}

impl IdentifiersDecoder_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_file(&self, data: BInputStream, header: HeaderSection, schema: SchemaWithData) -> IdentifiersDecoder {
        data.validate_magic_number(MAGIC_IDENTIFIERS, "identifiers".to_owned());
        let identifier_table = SortedArrayIdentifierTable::read(data, header.identifier_count);
        data.skip_padding();
        data.validate_magic_number(MAGIC_DEFINITION_STUBS, "definition stubs".to_owned());
        let m_directives = LinkedHashMap::new(((header.directive_count / 0.75f) + 1).to_int(), 0.75f);
        let m_types = LinkedHashMap::new(((header.type_def_count / 0.75f) + 1).to_int(), 0.75f);
        let indexed_defs = todo!("translate CallExpression at Kotlin line 93");
        return IdentifiersDecoder::new(identifier_table, indexed_defs, m_directives, m_types);
    }
}

// Kotlin line 122
pub struct DescriptionsDecoder {
    descriptions: Option<Vec<Option<String>>>,
}

impl DescriptionsDecoder {
    pub fn new(descriptions: Option<Vec<Option<String>>>) -> Self {
        Self { descriptions }
    }

    pub fn get(&self, index: i32) -> Option<String> {
        if self.descriptions == None { return None };
        if index >= self.descriptions.len() {
            todo!("map exception to Result at Kotlin line 135");
        };
        return self.descriptions[index];
    }
}

pub struct DescriptionsDecoder_Companion {

}

impl DescriptionsDecoder_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn read_descriptions(&self, data: BInputStream, header: HeaderSection) -> Vec<Option<String>> {
        if header.description_count == 0 {
            return vec![None];
        };
        data.validate_magic_number(MAGIC_DESCRIPTIONS, "descriptions".to_owned());
        data.read();
        let result = todo!("translate CallExpression at Kotlin line 152");
        data.skip_padding();
        return result;
    }

    pub fn skip(&self, data: BInputStream, header: HeaderSection) -> DescriptionsDecoder {
        if header.description_count > 0 {
            data.validate_magic_number(MAGIC_DESCRIPTIONS, "descriptions".to_owned());
            data.skip_bytes(header.description_bytes - WORD_SIZE);
            data.skip_padding();
        };
        return DescriptionsDecoder::new(None);
    }

    pub fn for_testing(&self, descriptions: Vec<Option<String>>) -> DescriptionsDecoder { DescriptionsDecoder::new(descriptions) }
}

// Kotlin line 176
pub struct SourceLocationsDecoder {
    pub data: BInputStream,
    pub header: HeaderSection,
    pub source_locations: Vec<Option<SourceLocation>>,
}

impl SourceLocationsDecoder {
    pub fn new(data: BInputStream, header: HeaderSection) -> Self {
        Self { data, header, source_locations: todo!("derive property at Kotlin line 183") }
    }

    pub fn get(&self, index: i32) -> Option<SourceLocation> { self.source_locations[index] }
}

// Kotlin line 206
pub struct TypeExpressionsDecoder {
    pub data: BInputStream,
    pub header: HeaderSection,
    pub identifiers: IdentifiersDecoder,
    pub type_exprs: Vec<TypeExpr<TypeDef>>,
}

impl TypeExpressionsDecoder {
    pub fn new(data: BInputStream, header: HeaderSection, identifiers: IdentifiersDecoder) -> Self {
        Self { data, header, identifiers, type_exprs: todo!("derive property at Kotlin line 219") }
    }

    pub fn get(&self, index: i32) -> TypeExpr<TypeDef> { self.type_exprs[todo!("translate BinaryExpression at Kotlin line 217")] }
}
