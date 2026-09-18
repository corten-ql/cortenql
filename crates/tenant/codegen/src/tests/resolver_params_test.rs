// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/ksp/ResolverParamsTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct ResolverParamsTest {

}

impl ResolverParamsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn node_holds_all_fields(&self) {
        let node = ResolverParams::Node::new("com.example.resolvers.ExampleNodeResolver".to_owned(), "ExampleNode".to_owned(), "com.example.resolverbases.NodeResolvers.ExampleNode".to_owned(), true, false);
        assert_eq!("com.example.resolvers.ExampleNodeResolver".to_owned(), node.impl_fqn);
        assert_eq!("ExampleNode".to_owned(), node.type_name);
        assert_eq!("com.example.resolverbases.NodeResolvers.ExampleNode".to_owned(), node.resolver_base_class);
        assert_eq!("ExampleNodeResolver".to_owned(), node.attribution);
        assert_eq!(true, node.is_batching);
        assert_eq!(false, node.is_selective);
    }

    pub fn node_data_class_equality_and_copy_work_correctly(&self) {
        let original = ResolverParams::Node::new("com.example.resolvers.ExampleNodeResolver".to_owned(), "ExampleNode".to_owned(), "com.example.resolverbases.NodeResolvers.ExampleNode".to_owned(), false, false);
        let copy = original.copy("OtherNode".to_owned());
        assert_eq!(original, original.copy());
        assert_eq!("OtherNode".to_owned(), copy.type_name);
        assert_eq!("com.example.resolvers.ExampleNodeResolver".to_owned(), copy.impl_fqn);
    }

    pub fn field_holds_all_required_properties(&self) {
        let provider = VariableProviderDescriptor::new("fromObjectField".to_owned(), "myVar".to_owned(), "some.path".to_owned());
        let field = ResolverParams::Field::new("com.example.resolvers.ExampleNameResolver".to_owned(), "ExampleNode".to_owned(), "name".to_owned(), "com.example.resolverbases.ExampleName".to_owned(), false, false, SelectionsBlock::new("fragment _ on ExampleNode { name }".to_owned(), vec![provider]), SelectionsBlock::new("fragment _ on Query { example { name } }".to_owned()));
        assert_eq!("com.example.resolvers.ExampleNameResolver".to_owned(), field.impl_fqn);
        assert_eq!("ExampleNode".to_owned(), field.type_name);
        assert_eq!("name".to_owned(), field.field_name);
        assert_eq!("com.example.resolverbases.ExampleName".to_owned(), field.resolver_base_class);
        assert_eq!("ExampleNameResolver".to_owned(), field.attribution);
        assert_eq!(false, field.is_batching);
        assert_eq!(false, field.is_selective);
        assert_eq!("fragment _ on ExampleNode { name }".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 74"));
        assert_eq!(1, todo!("translate SafeQualifiedExpression at Kotlin line 75"));
        assert_eq!(provider, todo!("translate SafeQualifiedExpression at Kotlin line 76"));
        assert_eq!("fragment _ on Query { example { name } }".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 77"));
    }

    pub fn field_with_null_optional_properties_holds_nulls(&self) {
        let field = ResolverParams::Field::new("com.example.resolvers.ExampleNameResolver".to_owned(), "ExampleNode".to_owned(), "name".to_owned(), "com.example.resolverbases.ExampleName".to_owned(), false, false, None, None);
        assert_null(field.object_selections);
        assert_null(field.query_selections);
    }

    pub fn field_data_class_equality_and_copy_work_correctly(&self) {
        let original = ResolverParams::Field::new("com.example.resolvers.ExampleNameResolver".to_owned(), "ExampleNode".to_owned(), "name".to_owned(), "com.example.resolverbases.ExampleName".to_owned(), false, false, None, None);
        let copy = original.copy("title".to_owned());
        assert_eq!(original, original.copy());
        assert_eq!("title".to_owned(), copy.field_name);
    }

    pub fn node_is_a_resolver_params(&self) {
        let node: ResolverParams = ResolverParams::Node::new("com.example.resolvers.ExampleNodeResolver".to_owned(), "ExampleNode".to_owned(), "com.example.resolverbases.NodeResolvers.ExampleNode".to_owned(), false, false);
        assert!(todo!("translate IsExpression at Kotlin line 125"));
    }

    pub fn field_is_a_resolver_params(&self) {
        let field: ResolverParams = ResolverParams::Field::new("com.example.resolvers.ExampleNameResolver".to_owned(), "ExampleNode".to_owned(), "name".to_owned(), "com.example.resolverbases.ExampleName".to_owned(), false, false, None, None);
        assert!(todo!("translate IsExpression at Kotlin line 141"));
    }

    pub fn variable_provider_descriptor_holds_kind_name_and_path(&self) {
        let provider = VariableProviderDescriptor::new("fromQueryField".to_owned(), "queryVar".to_owned(), "some.nested.path".to_owned());
        assert_eq!("fromQueryField".to_owned(), provider.kind);
        assert_eq!("queryVar".to_owned(), provider.name);
        assert_eq!("some.nested.path".to_owned(), provider.path);
    }

    pub fn variable_provider_descriptor_with_null_path_holds_null(&self) {
        let provider = VariableProviderDescriptor::new("fromObjectField".to_owned(), "myVar".to_owned(), None);
        assert_null(provider.path);
    }

    pub fn variable_provider_descriptor_data_class_equality_and_copy_work_correctly(&self) {
        let original = VariableProviderDescriptor::new("fromObjectField".to_owned(), "myVar".to_owned(), "root.field".to_owned());
        let copy = original.copy("otherVar".to_owned());
        assert_eq!(original, original.copy());
        assert_eq!("otherVar".to_owned(), copy.name);
        assert_eq!("fromObjectField".to_owned(), copy.kind);
    }

    pub fn per_source_descriptor_file_holds_nodes_and_fields_lists(&self) {
        let node = ResolverParams::Node::new("com.example.resolvers.ExampleNodeResolver".to_owned(), "ExampleNode".to_owned(), "com.example.resolverbases.NodeResolvers.ExampleNode".to_owned(), false, false);
        let field = ResolverParams::Field::new("com.example.resolvers.ExampleNameResolver".to_owned(), "ExampleNode".to_owned(), "name".to_owned(), "com.example.resolverbases.ExampleName".to_owned(), false, false, None, None);
        let descriptor_file = PerSourceDescriptorFile::new(vec![node], vec![field]);
        assert_eq!(vec![node], descriptor_file.nodes);
        assert_eq!(vec![field], descriptor_file.fields);
    }

    pub fn per_source_descriptor_file_data_class_equality_works(&self) {
        let a = PerSourceDescriptorFile::new(vec![], vec![]);
        let b = PerSourceDescriptorFile::new(vec![], vec![]);
        assert_eq!(a, b);
    }
}
