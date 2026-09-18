// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/ksp/RegistryExtractorProcessorTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 21
pub fn kotlin_version_1_9() -> Inferred { KotlinVersion::new(1, 9) }

// Kotlin line 23
pub struct RegistryExtractorProcessorTest {

}

impl RegistryExtractorProcessorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn process_writes_descriptor_file_for_each_source_file_containing_node_resolvers(&self) {
        let logger = RecordingKspLogger::new();
        let code_generator = RecordingCodeGenerator::new();
        let environment = fake_environment(logger, code_generator);
        let file = ks_file("com.example.feature.resolvers".to_owned(), "ExampleResolvers.kt".to_owned(), vec![ks_node_resolver("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), "ExampleNode".to_owned(), None)]);
        let node_resolver = ks_node_resolver_with_file("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), "ExampleNode".to_owned(), file);
        let file_with_resolver = ks_file("com.example.feature.resolvers".to_owned(), "ExampleResolvers.kt".to_owned(), vec![node_resolver]);
        let resolver = ks_resolver(vec![file_with_resolver], vec![node_resolver]);
        let processor = RegistryExtractorProcessor::new(environment);
        let deferred = processor.process(resolver);
        assert!(deferred.is_empty());
        assert_eq!(1, code_generator.outputs.len());
        let output_key = code_generator.outputs.keys.single();
        assert!(output_key.contains("viaduct-registry".to_owned()), output_key);
        assert!(output_key.contains("ExampleResolvers".to_owned()), output_key);
    }

    pub fn process_returns_empty_list_when_no_resolver_bearing_files_exist(&self) {
        let logger = RecordingKspLogger::new();
        let code_generator = RecordingCodeGenerator::new();
        let environment = fake_environment(logger, code_generator);
        let empty_file = ks_file("com.example.feature.resolvers".to_owned(), "NotAResolver.kt".to_owned(), vec![]);
        let resolver = ks_resolver(vec![empty_file]);
        let processor = RegistryExtractorProcessor::new(environment);
        let deferred = processor.process(resolver);
        assert!(deferred.is_empty());
        assert!(code_generator.outputs.is_empty());
    }

    pub fn process_skips_second_invocation_when_already_generated(&self) {
        let logger = RecordingKspLogger::new();
        let code_generator = RecordingCodeGenerator::new();
        let environment = fake_environment(logger, code_generator);
        let node_resolver = ks_node_resolver_with_file("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), "ExampleNode".to_owned(), ks_file("com.example.feature.resolvers".to_owned(), "ExampleResolvers.kt".to_owned()));
        let file_with_resolver = ks_file("com.example.feature.resolvers".to_owned(), "ExampleResolvers.kt".to_owned(), vec![node_resolver]);
        let resolver = ks_resolver(vec![file_with_resolver], vec![node_resolver]);
        let processor = RegistryExtractorProcessor::new(environment);
        processor.process(resolver);
        let first_output_count = code_generator.outputs.len();
        processor.process(resolver);
        assert_eq!(first_output_count, code_generator.outputs.len());
        assert!(logger.loggings.todo!("translate CallExpression at Kotlin line 126"), todo!("translate StringTemplateExpression at Kotlin line 127"));
    }

    pub fn process_logs_number_of_generated_descriptor_files(&self) {
        let logger = RecordingKspLogger::new();
        let code_generator = RecordingCodeGenerator::new();
        let environment = fake_environment(logger, code_generator);
        let node_resolver = ks_node_resolver_with_file("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), "ExampleNode".to_owned(), ks_file("com.example.feature.resolvers".to_owned(), "ExampleResolvers.kt".to_owned()));
        let file_with_resolver = ks_file("com.example.feature.resolvers".to_owned(), "ExampleResolvers.kt".to_owned(), vec![node_resolver]);
        let resolver = ks_resolver(vec![file_with_resolver], vec![node_resolver]);
        let processor = RegistryExtractorProcessor::new(environment);
        processor.process(resolver);
        assert!(logger.loggings.todo!("translate CallExpression at Kotlin line 160"), todo!("translate StringTemplateExpression at Kotlin line 161"));
    }

    pub fn process_writes_descriptor_file_for_source_files_containing_field_resolvers(&self) {
        let logger = RecordingKspLogger::new();
        let code_generator = RecordingCodeGenerator::new();
        let environment = fake_environment(logger, code_generator);
        let containing_file = ks_file("com.example.feature.resolvers".to_owned(), "FieldResolvers.kt".to_owned());
        let field_base = ks_class_declaration("com.example.feature.resolverbases.ExampleName".to_owned(), "ExampleName".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("ResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 184"), todo!("translate BinaryExpression at Kotlin line 185"), todo!("translate BinaryExpression at Kotlin line 186"), todo!("translate BinaryExpression at Kotlin line 187")))], vec![], None, vec![]);
        let field_resolver = ks_class_declaration("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNameResolver".to_owned(), "com.example.feature.resolvers".to_owned(), vec![], vec![field_base], containing_file, vec![]);
        let file_with_field_resolver = ks_file("com.example.feature.resolvers".to_owned(), "FieldResolvers.kt".to_owned(), vec![field_resolver]);
        let resolver = ks_resolver(vec![file_with_field_resolver], vec![field_resolver]);
        let processor = RegistryExtractorProcessor::new(environment);
        processor.process(resolver);
        assert_eq!(set_of("viaduct-registry/com/example/feature/resolvers/FieldResolvers.json".to_owned()), code_generator.outputs.keys);
        let json = code_generator.outputs.values.single();
        assert!(json.contains("\"fieldName\" : \"name\"".to_owned()), json);
        assert!(json.contains("\"typeName\" : \"ExampleNode\"".to_owned()), json);
    }

    pub fn process_captures_bootstrap_class_from_tenant_bootstrapper_annotated_class_in_descriptor(&self) {
        let logger = RecordingKspLogger::new();
        let code_generator = RecordingCodeGenerator::new();
        let environment = fake_environment(logger, code_generator);
        let bootstrapper_file = ks_file("com.example.feature".to_owned(), "FeatureTenantBootstrapper.kt".to_owned());
        let bootstrapper_class = ks_class_declaration("com.example.feature.FeatureTenantBootstrapper".to_owned(), "FeatureTenantBootstrapper".to_owned(), "com.example.feature".to_owned(), bootstrapper_file);
        let file_with_bootstrapper = ks_file("com.example.feature".to_owned(), "FeatureTenantBootstrapper.kt".to_owned(), vec![bootstrapper_class]);
        let resolver = ks_resolver(vec![file_with_bootstrapper], vec![bootstrapper_class]);
        let processor = RegistryExtractorProcessor::new(environment);
        processor.process(resolver);
        assert_eq!(1, code_generator.outputs.len());
        let json = code_generator.outputs.values.single();
        assert!(json.contains("com.example.feature.FeatureTenantBootstrapper".to_owned()), json);
        assert!(json.contains("bootstrapClass".to_owned()), json);
    }

    pub fn process_emits_no_bootstrap_class_when_no_tenant_bootstrapper_annotation_present(&self) {
        let logger = RecordingKspLogger::new();
        let code_generator = RecordingCodeGenerator::new();
        let environment = fake_environment(logger, code_generator);
        let node_resolver = ks_node_resolver_with_file("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNodeResolver".to_owned(), "com.example.feature.resolvers".to_owned(), "ExampleNode".to_owned(), ks_file("com.example.feature.resolvers".to_owned(), "ExampleResolvers.kt".to_owned()));
        let file_with_resolver = ks_file("com.example.feature.resolvers".to_owned(), "ExampleResolvers.kt".to_owned(), vec![node_resolver]);
        let resolver = ks_resolver(vec![file_with_resolver], vec![node_resolver]);
        let processor = RegistryExtractorProcessor::new(environment);
        processor.process(resolver);
        let json = code_generator.outputs.values.single();
        assert_false(json.contains("bootstrapClass".to_owned()), json);
    }

    pub fn process_produces_no_output_when_node_resolvers_lack_resolver(&self) {
        let logger = RecordingKspLogger::new();
        let code_generator = RecordingCodeGenerator::new();
        let environment = fake_environment(logger, code_generator);
        let containing_file = ks_file("com.example.feature.resolvers".to_owned(), "DraftResolvers.kt".to_owned());
        let node_base = ks_class_declaration("com.example.feature.resolverbases.NodeResolvers.Widget".to_owned(), "Widget".to_owned(), "com.example.feature.resolverbases".to_owned(), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 311"), todo!("translate BinaryExpression at Kotlin line 311"), todo!("translate BinaryExpression at Kotlin line 311")))], vec![], None, vec![]);
        let draft_resolver = ks_class_declaration("com.example.feature.resolvers.WidgetResolverDraft".to_owned(), "WidgetResolverDraft".to_owned(), "com.example.feature.resolvers".to_owned(), vec![], vec![node_base], containing_file, vec![]);
        let file_with_draft = ks_file("com.example.feature.resolvers".to_owned(), "DraftResolvers.kt".to_owned(), vec![draft_resolver]);
        let resolver = ks_resolver(vec![file_with_draft]);
        let processor = RegistryExtractorProcessor::new(environment);
        let deferred = processor.process(resolver);
        assert!(deferred.is_empty());
        assert!(code_generator.outputs.is_empty(), "Expected no descriptor output for draft resolvers without @Resolver".to_owned());
    }
}

// Kotlin line 345
fn fake_environment(logger: RecordingKspLogger, code_generator: RecordingCodeGenerator) -> SymbolProcessorEnvironment {
    return SymbolProcessorEnvironment::new(HashMap::new(), KOTLIN_VERSION_1_9, code_generator, logger);
}

// Kotlin line 357
fn ks_resolver(files: Vec<KSFile>, bootstrapper_annotated: Vec<KSAnnotated>, resolver_annotated: Vec<KSAnnotated>) -> Resolver {
    let tenant_bootstrapper_fqn = require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 362").qualified_name);
    let resolver_annotation_fqn = require_not_null(todo!("translate ClassLiteralExpression at Kotlin line 363").qualified_name);
    return todo!("translate CallExpression at Kotlin line 364");
}

// Kotlin line 379
fn ks_node_resolver(qualified_name: String, simple_name: String, package_name: String, type_name: String, containing_file: Option<KSFile>) -> KSClassDeclaration {
    let base = ks_class_declaration(format!("{}.resolverbases.NodeResolvers.{}", package_name, simple_name), simple_name, format!("{}.resolverbases", package_name), vec![ks_annotation("NodeResolverFor".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 391"), todo!("translate BinaryExpression at Kotlin line 391"), todo!("translate BinaryExpression at Kotlin line 391")))], vec![], None, vec![]);
    return ks_class_declaration(qualified_name, simple_name, package_name, vec![ks_annotation("Resolver".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 405"), todo!("translate BinaryExpression at Kotlin line 406"), todo!("translate BinaryExpression at Kotlin line 407")))], vec![base], containing_file, vec![]);
}

// Kotlin line 417
fn ks_node_resolver_with_file(qualified_name: String, simple_name: String, package_name: String, type_name: String, containing_file: KSFile) -> KSClassDeclaration {
    return ks_node_resolver(qualified_name, simple_name, package_name, type_name, containing_file);
}

// Kotlin line 433
fn ks_file(package_name: String, file_name: String, declarations: Vec<KSDeclaration>) -> KSFile {
    let package_name_value = ks_name(package_name);
    let identity = format!("{}/{}", package_name, file_name);
    let file_path = if package_name.is_blank() { file_name } else { todo!("translate StringTemplateExpression at Kotlin line 440") };
    return todo!("translate CallExpression at Kotlin line 442");
}

// Kotlin line 459
fn ks_class_declaration(qualified_name: String, simple_name: String, package_name: String, annotations: Vec<KSAnnotation>, super_declarations: Vec<KSClassDeclaration>, containing_file: Option<KSFile>, declarations: Vec<KSDeclaration>) -> KSClassDeclaration {
    let qualified_name_value = ks_name(qualified_name);
    let simple_name_value = ks_name(simple_name);
    let package_name_value = ks_name(package_name);
    let super_types = super_declarations.todo!("translate CallExpression at Kotlin line 471");
    return todo!("translate CallExpression at Kotlin line 473");
}

// Kotlin line 489
fn ks_annotation(simple_name: String, args: HashMap<String, Option<KotlinAny>>) -> KSAnnotation {
    let short_name = ks_name(simple_name);
    let arguments = args.todo!("translate CallExpression at Kotlin line 494");
    return todo!("translate CallExpression at Kotlin line 496");
}

// Kotlin line 506
fn ks_value_argument(name: String, value: Option<KotlinAny>) -> KSValueArgument {
    let argument_name = ks_name(name);
    return todo!("translate CallExpression at Kotlin line 512");
}

// Kotlin line 522
fn ks_type_reference(declaration: KSClassDeclaration) -> KSTypeReference {
    let type_ = todo!("translate CallExpression at Kotlin line 523");
    return todo!("translate CallExpression at Kotlin line 531");
}

// Kotlin line 540
fn ks_name(value: String) -> KSName {
    return todo!("translate CallExpression at Kotlin line 541");
}

// Kotlin line 552
fn unsupported(name: String) -> ! {
    todo!("map exception to Result at Kotlin line 553");
}

// Kotlin line 556
fn proxy<T>(type_: Class<T>, handler: Box<dyn Fn(Method, Option<Vec<Option<KotlinAny>>>) -> Option<KotlinAny>>) -> T {
    return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 561");
}
