// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/ReadFiles.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 12
pub fn read_types_from_ur_ls(input_files: Vec<URL>) -> TypeDefinitionRegistry { read_types(input_files, todo!("translate LambdaExpression at Kotlin line 19"), todo!("translate LambdaExpression at Kotlin line 20")) }

// Kotlin line 23
pub fn read_types_from_files(input_files: Vec<File>) -> TypeDefinitionRegistry { read_types(input_files, todo!("translate LambdaExpression at Kotlin line 32"), todo!("translate LambdaExpression at Kotlin line 33")) }

// Kotlin line 36
pub fn read_types_from_files(input_files: Vec<File>, source_root: File) -> TypeDefinitionRegistry { read_types(input_files, todo!("translate LambdaExpression at Kotlin line 39"), todo!("translate LambdaExpression at Kotlin line 39")) }

// Kotlin line 41
pub fn read_types_from_files_with_locations(input_files: Vec<File>, source_root: File) -> TypeDefinitionRegistry { read_types(input_files, todo!("translate LambdaExpression at Kotlin line 48"), todo!("translate LambdaExpression at Kotlin line 49"), todo!("translate CallableReferenceExpression at Kotlin line 50")) }

// Kotlin line 53
pub fn invariant_source_name(receiver: File, separator: char) -> String { path.replace(separator, '/') }

// Kotlin line 63
fn read_types<T>(input_files: Vec<T>, to_reader: Box<dyn Fn(T) -> Reader>, to_path: Box<dyn Fn(T) -> String>, parse_sources: Box<dyn Fn(Vec<(String, String)>) -> TypeDefinitionRegistry>) -> TypeDefinitionRegistry {
    return parse_sources(input_files.as_sequence().todo!("translate CallExpression at Kotlin line 70"));
}

// Kotlin line 76
pub fn read_types(input: String) -> TypeDefinitionRegistry {
    let result = TypeDefinitionRegistry::new();
    let doc = Parser::parse(input);
    result.merge(SchemaParser::new()::build_registry(doc));
    return result;
}
