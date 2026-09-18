// Draft only. Source core/shared/arbitrary-cli/src/test/kotlin/viaduct/arbitrary/cli/GenerateSchemaTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;

// Kotlin line 18
pub struct GenerateSchemaTest {
    pub temp_dir: Path,
}

impl GenerateSchemaTest {
    pub fn new() -> Self {
        Self { temp_dir: todo!("derive property at Kotlin line 20") }
    }

    fn generate(&self, seed: i32) -> Path { self.temp_dir.resolve(format!("schema-{}.graphqls", seed)).todo!("translate CallExpression at Kotlin line 24") }

    fn generate_derived(&self, name: String, inputs: Vec<Path>, variant: i64) -> String {
        let out = self.temp_dir.resolve(format!("{}.graphqls", name));
        let args = vec!["--output".to_owned(), out.to_string(), "--seed-variant".to_owned(), variant.to_string()] + inputs.todo!("translate CallExpression at Kotlin line 35");
        GenerateSchema::new()::main(args.to_typed_array());
        return out.read_text();
    }

    fn input(&self, name: String, content: String) -> Path { self.temp_dir.resolve(name).todo!("translate CallExpression at Kotlin line 43") }

    pub fn derived_schema_depends_on_contents_instead_of_file_paths_or_input_order(&self) {
        let a = input("a.txt".to_owned(), "codegen v1".to_owned());
        let same_as_a = input("a-copy.txt".to_owned(), "codegen v1".to_owned());
        let b = input("b.txt".to_owned(), "codegen v2".to_owned());
        let schema = generate_derived("original".to_owned(), vec![a, b]);
        assert_eq!(schema, generate_derived("repeated".to_owned(), vec![a, b]));
        assert_eq!(schema, generate_derived("relocated".to_owned(), vec![b, same_as_a]));
        b.write_text("codegen v3".to_owned());
        assert_not_equals(schema.substring_after("\n\n".to_owned()), generate_derived("changed".to_owned(), vec![a, b]).substring_after("\n\n".to_owned()));
    }

    pub fn changing_the_variant_generates_a_different_reproducible_schema(&self) {
        let source = input("codegen.txt".to_owned(), "codegen".to_owned());
        let original = generate_derived("original".to_owned(), vec![source]);
        let variant = generate_derived("variant".to_owned(), vec![source], 1);
        assert_not_equals(original.substring_after("\n\n".to_owned()), variant.substring_after("\n\n".to_owned()));
        assert_eq!(variant, generate_derived("repeated".to_owned(), vec![source], 1));
    }

    pub fn file_boundaries_affect_the_derived_schema(&self) {
        let split = generate_derived("split".to_owned(), vec![input("a.txt".to_owned(), "a".to_owned()), input("bc.txt".to_owned(), "bc".to_owned())]);
        let other_split = generate_derived("other-split".to_owned(), vec![input("ab.txt".to_owned(), "ab".to_owned()), input("c.txt".to_owned(), "c".to_owned())]);
        assert_not_equals(split.substring_after("\n\n".to_owned()), other_split.substring_after("\n\n".to_owned()));
    }

    pub fn explicit_seed_reproduces_the_derived_schema(&self) {
        let schema = generate_derived("derived".to_owned(), vec![input("codegen.txt".to_owned(), "codegen".to_owned())], Long::min_value);
        let seed = schema.line_sequence().todo!("translate CallExpression at Kotlin line 80").remove_prefix("# seed=".to_owned());
        let out = self.temp_dir.resolve("reproduced.graphqls".to_owned());
        GenerateSchema::new()::main(vec!["--output".to_owned(), out.to_string(), "--seed".to_owned(), seed]);
        assert_eq!(schema, out.read_text());
    }

    pub fn inputs_alone_use_variant_zero_and_variant_alone_is_deterministic(&self) {
        let source = input("codegen.txt".to_owned(), "codegen".to_owned());
        let out = self.temp_dir.resolve("inputs-only.graphqls".to_owned());
        GenerateSchema::new()::main(vec!["--output".to_owned(), out.to_string(), "--seed-input".to_owned(), source.to_string()]);
        assert_eq!(generate_derived("explicit-zero".to_owned(), vec![source]), out.read_text());
        assert_eq!(generate_derived("variant-only".to_owned(), vec![], 1), generate_derived("repeated".to_owned(), vec![], 1));
    }

    pub fn explicit_seed_cannot_be_combined_with_derived_seed_options(&self) {
        let out = self.temp_dir.resolve("conflict.graphqls".to_owned()).to_string();
        todo!("translate CallExpression at Kotlin line 102");
        let source = input("codegen.txt".to_owned(), "codegen".to_owned());
        todo!("translate CallExpression at Kotlin line 106");
    }

    pub fn generated_schema_fragment_is_valid_sdl_and_covers_every_type_kind_it_guarantees(&self) {
        let observed_directives = HashSet::new();
        todo!("translate ForExpression at Kotlin line 116");
        assert_eq!(set_of("idOf".to_owned(), "resolver".to_owned()), observed_directives);
    }

    pub fn generated_schema_fragment_has_no_type_names_differing_only_by_case(&self) {
        todo!("translate ForExpression at Kotlin line 163");
    }
}
