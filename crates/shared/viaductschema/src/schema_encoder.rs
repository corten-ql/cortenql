// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/SchemaEncoder.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct SchemaEncoder {
    pub out: BOutputStream,
    pub schema_info: SchemaInfo,
    pub constants_encoder: ConstantsEncoder,
}

impl SchemaEncoder {
    pub fn new(out: BOutputStream, schema_info: SchemaInfo, constants_encoder: ConstantsEncoder) -> Self {
        Self { out, schema_info, constants_encoder }
    }

    pub fn encode(&self) {
        HeaderSection::from(self.schema_info, self.constants_encoder)::encode(self.out);
        self.out.write_int(MAGIC_IDENTIFIERS);
        SortedArrayIdentifierTable::write(self.schema_info.identifiers.as_iterable(), self.out);
        self.out.pad();
        self.out.write_int(MAGIC_DEFINITION_STUBS);
        todo!("translate ForExpression at Kotlin line 25");
        self.out.write_int(MAGIC_SOURCE_LOCATIONS);
        self.out.write_utf8_string("".to_owned());
        todo!("translate ForExpression at Kotlin line 32");
        self.out.pad();
        self.out.write_int(MAGIC_DESCRIPTIONS);
        self.out.write_utf8_string("".to_owned());
        todo!("translate ForExpression at Kotlin line 40");
        self.out.pad();
        self.constants_encoder.encode_simple_values(self.out);
        self.constants_encoder.encode_compound_values(self.out, todo!("translate CallableReferenceExpression at Kotlin line 49"));
        self.out.write_int(MAGIC_TYPE_EXPRS);
        todo!("translate ForExpression at Kotlin line 53");
        self.out.write_int(MAGIC_ROOT_TYPES);
        let query_type_name = todo!("translate SafeQualifiedExpression at Kotlin line 62");
        self.out.write_int(todo!("translate SafeQualifiedExpression at Kotlin line 63").unwrap_or_else(|| UNDEFINED_ROOT_MARKER));
        let mutation_type_name = todo!("translate SafeQualifiedExpression at Kotlin line 65");
        self.out.write_int(todo!("translate SafeQualifiedExpression at Kotlin line 66").unwrap_or_else(|| UNDEFINED_ROOT_MARKER));
        let subscription_type_name = todo!("translate SafeQualifiedExpression at Kotlin line 68");
        self.out.write_int(todo!("translate SafeQualifiedExpression at Kotlin line 69").unwrap_or_else(|| UNDEFINED_ROOT_MARKER));
        encode_definitions();
    }
}
