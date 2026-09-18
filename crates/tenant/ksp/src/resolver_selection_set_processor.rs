// Draft only. Source core/tenant/ksp/src/main/kotlin/viaduct/ksp/validation/ResolverSelectionSetProcessor.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 15
pub struct ResolverSelectionSetProcessor {
    pub environment: SymbolProcessorEnvironment,
    code_generator: CodeGenerator,
    logger: KSPLogger,
    fragments_output_file: Option<String>,
    has_generated_fragments: bool,
}

impl ResolverSelectionSetProcessor {
    pub fn new(environment: SymbolProcessorEnvironment) -> Self {
        Self { environment, code_generator: environment.code_generator, logger: environment.logger, fragments_output_file: environment.options[FRAGMENTS_OUTPUT_OPTION], has_generated_fragments: false }
    }

    pub fn process(&self, ksp_resolver: Resolver) -> Vec<KSAnnotated> {
        let annotation_specs = vec![];
        let resolver_files = HashSet::new();
        ksp_resolver.get_all_files().todo!("translate CallExpression at Kotlin line 46");
        validate_resolvers(annotation_specs);
        let fragment_specs = annotation_specs.todo!("translate CallExpression at Kotlin line 61");
        if self.fragments_output_file != None && fragment_specs.is_not_empty() && !self.has_generated_fragments {
            generate_resolver_fragments_graph_ql(resolver_files, fragment_specs, self.fragments_output_file);
            self.has_generated_fragments = true;
        };
        return vec![];
    }

    pub fn generate_resolver_fragments_graph_ql(&self, resolver_files: HashSet<KSFile>, resolver_specs: Vec<ResolverFragmentSpec>, output_file_name: String) {
        todo!("translate TryExpression at Kotlin line 75");
    }

    pub fn get_resolver_annotation_spec(&self, source_file_name: String) -> Option<ResolverAnnotationSpec> {
        let resolver_annotations = self.annotations.todo!("translate CallExpression at Kotlin line 99");
        if resolver_annotations.to_list().len() > 1 {
            todo!("map exception to Result at Kotlin line 102");
        };
        let resolver_annotation = resolver_annotations.first_or_null().unwrap_or_else(|| return None);
        let fragments = vec![];
        let mut variables = vec![];
        resolver_annotation.arguments.todo!("translate CallExpression at Kotlin line 110");
        let variables_annotations = self.declarations.filter_is_instance().todo!("translate CallExpression at Kotlin line 146").to_list();
        if variables_annotations.len() > 1 {
            todo!("map exception to Result at Kotlin line 150");
        };
        let variables_provider_var_names = todo!("translate SafeQualifiedExpression at Kotlin line 155").unwrap_or_else(|| HashSet::new());
        let type_name = self.simple_name.as_string();
        let metadata = Metadata::new(self.package_name.as_string(), type_name, source_file_name, todo!("translate SafeQualifiedExpression at Kotlin line 166").unwrap_or_else(|| type_name), todo!("translate SafeQualifiedExpression at Kotlin line 167").unwrap_or_else(|| ResolverFragmentType::object));
        return ResolverAnnotationSpec::new(fragments, variables, metadata, variables_provider_var_names);
    }

    fn validate_resolvers(&self, annotation_specs: Vec<ResolverAnnotationSpec>) {
        let errors = vec![];
        todo!("translate SafeQualifiedExpression at Kotlin line 185");
        if errors.is_not_empty() {
            todo!("map exception to Result at Kotlin line 189");
        };
    }
}

// Kotlin line 194
pub const FRAGMENTS_OUTPUT_OPTION: &'static str = "fragmentsOutputFile";

// Kotlin line 197
pub const VARIABLE_UNSET_STRING_VALUE: &'static str = "XY!#* N0T S3T!";

// Kotlin line 200
fn get_arg_string(receiver: KSAnnotation, arg_name: String) -> Option<String> { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 200") }

// Kotlin line 202
fn get_arg_string_or_null(receiver: KSAnnotation, arg_name: String) -> Option<String> { todo!("translate SafeQualifiedExpression at Kotlin line 202") }

// Kotlin line 204
pub fn parse_variable_names_from_types(types: Vec<String>) -> HashSet<String> { types.todo!("translate CallExpression at Kotlin line 206").todo!("translate CallExpression at Kotlin line 207").to_set() }
