// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/GJSchema.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::bit_vector::BitVector;
use vd_shared_utils::timer::Timer;

// Kotlin line 37
pub fn gj_schema_from_ur_ls(input_files: Vec<URL>) -> SchemaWithData { gj_schema_from_registry(read_types_from_ur_ls(input_files)) }

// Kotlin line 40
pub fn gj_schema_from_files(input_files: Vec<File>, timer: Timer) -> SchemaWithData {
    let type_def_registry = timer.todo!("translate CallExpression at Kotlin line 44");
    return gj_schema_from_registry(type_def_registry, timer);
}

// Kotlin line 48
pub fn gj_schema_from_registry(registry: TypeDefinitionRegistry, timer: Timer) -> SchemaWithData {
    let unexecutable_schema = timer.todo!("translate CallExpression at Kotlin line 54");
    return timer.todo!("translate CallExpression at Kotlin line 57");
}

// Kotlin line 60
pub fn gj_schema_from_schema(schema: GraphQLSchema) -> SchemaWithData {
    let result = SchemaWithData::new();
    let types = HashMap::new();
    todo!("translate ForExpression at Kotlin line 66");
    let directives = schema.directives.todo!("translate CallExpression at Kotlin line 81");
    let decoder = GraphQLSchemaDecoder::new(schema, types, directives);
    types.values.todo!("translate CallExpression at Kotlin line 86");
    directives.values.todo!("translate CallExpression at Kotlin line 105");
    let query_type_def = root_def(types, todo!("translate SafeQualifiedExpression at Kotlin line 110"), "Query".to_owned()).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 111"));
    let mutation_type_def = root_def(types, todo!("translate SafeQualifiedExpression at Kotlin line 112"), "Mutation".to_owned());
    let subscription_type_def = root_def(types, todo!("translate SafeQualifiedExpression at Kotlin line 113"), "Subscription".to_owned());
    result.populate(directives, types, query_type_def, mutation_type_def, subscription_type_def);
    return result;
}

// Kotlin line 119
fn root_def(types: HashMap<String, TypeDef>, name: Option<String>, std_name: String) -> Option<Object> {
    let result = todo!("translate SafeQualifiedExpression at Kotlin line 124");
    if result != None {
        todo!("translate CallExpression at Kotlin line 126");
        return result;
    };
    return None;
}

// Kotlin line 134
pub fn to_type_expr(receiver: SchemaWithData, gtype: GraphQLType) -> TypeExpr<TypeDef> {
    let mut base_type_nullable = true;
    let mut list_nullable = ViaductSchema::type_expr::no_wrappers;
    let mut t = gtype;
    if GraphQLTypeUtil::is_wrapped(t) {
        let wrapper_builder = BitVector::Builder::new();
        todo!("translate DoWhileExpression at Kotlin line 142");
        list_nullable = wrapper_builder.build();
    };
    let base_type_def_name = GraphQLTypeUtil::unwrap_all(gtype)::name;
    let base_type_def = types[base_type_def_name].unwrap_or_else(|| error(format!("Type not found: {}", base_type_def_name)));
    return ViaductSchema::TypeExpr::new(base_type_def, base_type_nullable, list_nullable);
}
