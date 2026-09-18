// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/kotlingen/NodeResolverGeneratorTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::base_type_mapper::ViaductBaseTypeMapper;
use vd_shared_utils::h_map::HMap;

// Kotlin line 13
pub struct NodeResolverGeneratorTest {

}

impl NodeResolverGeneratorTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn gen_(&self, types: (String, bool, bool)) -> Option<String> {
        let contents = gen_node_resolvers(types.todo!("translate CallExpression at Kotlin line 16"), "pkg.tenant".to_owned(), "pkg.grts".to_owned());
        return todo!("translate SafeQualifiedExpression at Kotlin line 20");
    }

    pub fn empty(&self) {
        assert_null(gen_());
    }

    pub fn non_selective_node_context_does_not_expose_client_selections(&self) {
        let contents = todo!("translate PostfixExpression at Kotlin line 30");
        assert!(contents.contains("viaduct.api.context.NodeExecutionContext<pkg.grts.Foo>".to_owned()));
        assert_false(contents.contains("SelectiveNodeExecutionContext".to_owned()));
        assert_false(contents.contains("fun selections()".to_owned()));
        assert_false(contents.contains("batchResolve".to_owned()));
    }

    pub fn generates_node_resolvers(&self) {
        let contents = gen_(Triple::new("Foo".to_owned(), false, false), Triple::new("Bar".to_owned(), true, false));
        assert_not_null(contents);
        todo!("translate PostfixExpression at Kotlin line 43");
        assert!(contents.contains("package pkg.tenant.resolverbases".to_owned()));
        assert!(contents.contains("NodeResolverFor(typeName = \"Foo\", isSelective = false, isBatching = false)".to_owned()));
        assert!(contents.contains("abstract class Foo : viaduct.api.ResolverBase<pkg.grts.Foo>, NodeResolverBase<pkg.grts.Foo>, viaduct.api.internal.BaseUnbatchedNodeResolver".to_owned()));
        assert!(contents.contains("final override suspend fun invokeNodeResolver(".to_owned()));
        assert!(contents.contains("Context(context as viaduct.api.context.NodeExecutionContext<pkg.grts.Foo>)".to_owned()));
        assert!(contents.contains("@InternalApi internal val inner: viaduct.api.context.NodeExecutionContext<pkg.grts.Foo>".to_owned()));
        assert!(contents.contains("NodeResolverFor(typeName = \"Bar\", isSelective = true, isBatching = false)".to_owned()));
        assert!(contents.contains("abstract class Bar : viaduct.api.ResolverBase<pkg.grts.Bar>, NodeResolverBase<pkg.grts.Bar>, viaduct.api.internal.BaseUnbatchedNodeResolver".to_owned()));
        assert!(contents.contains("viaduct.api.context.SelectiveNodeExecutionContext<pkg.grts.Bar>".to_owned()));
        assert!(contents.contains("override fun selections(): SelectionSet<pkg.grts.Bar> = inner.selections()".to_owned()));
        assert!(contents.contains("override fun ownedSelections(): viaduct.api.select.SelectionSet<pkg.grts.Bar>".to_owned()));
    }

    pub fn generates_typed_delegating_adapter_for_batching_node_resolver(&self) {
        let contents = gen_(Triple::new("Foo".to_owned(), false, true));
        assert_not_null(contents);
        todo!("translate PostfixExpression at Kotlin line 67");
        assert!(contents.contains("viaduct.api.internal.BaseBatchedNodeResolver".to_owned()));
        assert!(contents.contains("abstract suspend fun batchResolve(contexts: List<Context>): Map<Context, FieldValue<pkg.grts.Foo>>".to_owned()));
        assert!(contents.contains("final override suspend fun invokeNodeBatchResolver(".to_owned()));
        assert!(contents.contains("contexts: List<viaduct.api.context.NodeExecutionContext<*>>".to_owned()));
        assert!(contents.contains("Context(it as viaduct.api.context.NodeExecutionContext<pkg.grts.Foo>)".to_owned()));
        assert!(contents.contains("return batchResolve(wrappedContexts).mapKeys { it.key.inner }".to_owned()));
        assert!(contents.contains("@InternalApi internal val inner: viaduct.api.context.NodeExecutionContext<pkg.grts.Foo>".to_owned()));
    }

    pub fn generate_node_resolvers_generates_correct_output(&self) {
        let schema = todo!("translate ObjectLiteralExpression at Kotlin line 92");
        let args = Args::new("pkg.tenant".to_owned(), "pkg".to_owned(), "tenant_name".to_owned(), "pkg.grts".to_owned(), File::new("".to_owned()), File::new("".to_owned()), File::new("".to_owned()), ViaductBaseTypeMapper::new(schema));
        schema.generate_node_resolvers(args);
        let contents = gen_(Triple::new("Foo".to_owned(), false, false), Triple::new("Bar".to_owned(), false, false));
        assert_not_null(contents);
        todo!("translate PostfixExpression at Kotlin line 118");
        assert!(contents.contains("package pkg.tenant.resolverbases".to_owned()));
        assert!(contents.contains("NodeResolverFor(typeName = \"Foo\", isSelective = false, isBatching = false)".to_owned()));
        assert!(contents.contains("abstract class Foo : viaduct.api.ResolverBase<pkg.grts.Foo>, NodeResolverBase<pkg.grts.Foo>, viaduct.api.internal.BaseUnbatchedNodeResolver".to_owned()));
        assert!(contents.contains("NodeResolverFor(typeName = \"Bar\", isSelective = false, isBatching = false)".to_owned()));
        assert!(contents.contains("abstract class Bar : viaduct.api.ResolverBase<pkg.grts.Bar>, NodeResolverBase<pkg.grts.Bar>, viaduct.api.internal.BaseUnbatchedNodeResolver".to_owned()));
    }

    fn mock_type_def(&self, name: String) -> TypeDef {
        return todo!("translate ObjectLiteralExpression at Kotlin line 128");
    }

    fn mock_directive(&self) -> Directive {
        return todo!("translate ObjectLiteralExpression at Kotlin line 154");
    }

    fn mock_applied_directive(&self) -> AppliedDirective<KotlinAny> {
        return ViaductSchema::applied_directive::of(mock_directive(), map_of(todo!("translate BinaryExpression at Kotlin line 176")));
    }
}
