// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/ksp/ResolverParamsJsonCodecTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct ResolverParamsJsonCodecTest {

}

impl ResolverParamsJsonCodecTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn encode_writes_expected_node_descriptor(&self) {
        let codec = ResolverParamsJsonCodec::new();
        let json = codec.encode(PerSourceDescriptorFile::new(vec![ResolverParams::Node::new("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNode".to_owned(), "com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), false, false)], vec![], "viaduct.api.grts".to_owned()));
        todo!("translate BinaryExpression at Kotlin line 30");
    }

    pub fn decode_reads_encoded_descriptor_file(&self) {
        let codec = ResolverParamsJsonCodec::new();
        let descriptor_file = codec.decode(todo!("translate StringTemplateExpression at Kotlin line 54").trim_indent());
        assert_eq!(1, descriptor_file.nodes.len());
        assert!(descriptor_file.fields.is_empty());
        let node = descriptor_file.nodes.single();
        assert_eq!("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), node.impl_fqn);
        assert_eq!("ExampleNode".to_owned(), node.type_name);
        assert_eq!("com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), node.resolver_base_class);
        assert_eq!("ExampleNodeResolver".to_owned(), node.attribution);
        assert_eq!(false, node.is_batching);
        assert_eq!(false, node.is_selective);
    }

    pub fn encode_and_decode_round_trip_preserves_descriptor_file(&self) {
        let codec = ResolverParamsJsonCodec::new();
        let original = PerSourceDescriptorFile::new(vec![ResolverParams::Node::new("com.example.feature.resolvers.ExampleNodeResolver".to_owned(), "ExampleNode".to_owned(), "com.example.feature.resolverbases.NodeResolvers.ExampleNode".to_owned(), false, false)], vec![]);
        let decoded = codec.decode(codec.encode(original));
        assert_eq!(original, decoded);
    }

    pub fn encode_writes_expected_field_descriptor_without_selections(&self) {
        let codec = ResolverParamsJsonCodec::new();
        let json = codec.encode(PerSourceDescriptorFile::new(vec![], vec![ResolverParams::Field::new("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNode".to_owned(), "name".to_owned(), "com.example.feature.resolverbases.ExampleName".to_owned(), false, false, None, None)], "viaduct.api.grts".to_owned()));
        todo!("translate BinaryExpression at Kotlin line 126");
    }

    pub fn encode_writes_expected_field_descriptor_with_object_selections_and_variables_providers(&self) {
        let codec = ResolverParamsJsonCodec::new();
        let json = codec.encode(PerSourceDescriptorFile::new(vec![], vec![ResolverParams::Field::new("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNode".to_owned(), "name".to_owned(), "com.example.feature.resolverbases.ExampleName".to_owned(), false, false, SelectionsBlock::new("fragment _ on ExampleNode { firstName lastName }".to_owned(), vec![VariableProviderDescriptor::new("fromArgument".to_owned(), "includeDetails".to_owned(), "includeDetails".to_owned())]), None)], "viaduct.api.grts".to_owned()));
        todo!("translate BinaryExpression at Kotlin line 180");
    }

    pub fn encode_writes_expected_field_descriptor_with_both_object_selections_and_query_selections(&self) {
        let codec = ResolverParamsJsonCodec::new();
        let json = codec.encode(PerSourceDescriptorFile::new(vec![], vec![ResolverParams::Field::new("com.example.feature.resolvers.GreetingResolver".to_owned(), "Character".to_owned(), "greeting".to_owned(), "com.example.feature.resolverbases.CharacterResolvers.Greeting".to_owned(), false, false, SelectionsBlock::new("fragment _ on Character { name }".to_owned()), SelectionsBlock::new("fragment _ on Query { viewer { displayName } }".to_owned()))], "viaduct.api.grts".to_owned()));
        todo!("translate BinaryExpression at Kotlin line 238");
    }

    pub fn decode_reads_encoded_field_descriptor(&self) {
        let codec = ResolverParamsJsonCodec::new();
        let descriptor_file = codec.decode(todo!("translate StringTemplateExpression at Kotlin line 273").trim_indent());
        assert!(descriptor_file.nodes.is_empty());
        assert_eq!(1, descriptor_file.fields.len());
        let field = descriptor_file.fields.single();
        assert_eq!("com.example.feature.resolvers.ExampleNameResolver".to_owned(), field.impl_fqn);
        assert_eq!("ExampleNode".to_owned(), field.type_name);
        assert_eq!("name".to_owned(), field.field_name);
        assert_eq!("com.example.feature.resolverbases.ExampleName".to_owned(), field.resolver_base_class);
        assert_eq!("ExampleNameResolver".to_owned(), field.attribution);
        assert_eq!(false, field.is_batching);
        assert_eq!(false, field.is_selective);
        assert_eq!("fragment _ on ExampleNode { firstName lastName }".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 309"));
        assert_eq!(1, todo!("translate SafeQualifiedExpression at Kotlin line 310"));
        let provider = todo!("translate SafeQualifiedExpression at Kotlin line 311");
        assert_eq!("fromArgument".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 312"));
        assert_eq!("includeDetails".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 313"));
        assert_eq!("includeDetails".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 314"));
        assert_null(field.query_selections);
    }

    pub fn encode_and_decode_round_trip_preserves_field_descriptor(&self) {
        let codec = ResolverParamsJsonCodec::new();
        let original = PerSourceDescriptorFile::new(vec![], vec![ResolverParams::Field::new("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNode".to_owned(), "name".to_owned(), "com.example.feature.resolverbases.ExampleName".to_owned(), false, false, SelectionsBlock::new("fragment _ on ExampleNode { firstName lastName }".to_owned(), vec![VariableProviderDescriptor::new("fromArgument".to_owned(), "x".to_owned(), "x".to_owned())]), None)]);
        let decoded = codec.decode(codec.encode(original));
        assert_eq!(original, decoded);
    }

    pub fn encode_and_decode_round_trip_preserves_named_operations(&self) {
        let codec = ResolverParamsJsonCodec::new();
        let original = PerSourceDescriptorFile::new(vec![OperationDescriptor::new("{ echo }".to_owned(), OperationKind::query, "com.example.feature.EchoQuery".to_owned()), OperationDescriptor::new("mutation { record }".to_owned(), OperationKind::mutation, "com.example.feature.RecordMutation".to_owned())]);
        let decoded = codec.decode(codec.encode(original));
        assert_eq!(original, decoded);
    }

    pub fn encode_and_decode_round_trip_preserves_provided_variables(&self) {
        let codec = ResolverParamsJsonCodec::new();
        let original = PerSourceDescriptorFile::new(vec![], vec![ResolverParams::Field::new("com.example.feature.resolvers.ExampleNameResolver".to_owned(), "ExampleNode".to_owned(), "name".to_owned(), "com.example.feature.resolverbases.ExampleName".to_owned(), false, false, SelectionsBlock::new("fragment _ on ExampleNode { name }".to_owned(), vec![VariableProviderDescriptor::new("fromArgument".to_owned(), "experiment".to_owned(), "experiment".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 385")))]), None)]);
        let decoded = codec.decode(codec.encode(original));
        assert_eq!(original, decoded);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 398")), todo!("translate SafeQualifiedExpression at Kotlin line 399"));
    }
}
