// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/ksp/ResolverParamsJsonCodec.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct ResolverParamsJsonCodec {
    encoder: ObjectMapper,
    encoder_writer: Inferred,
    decoder: ObjectMapper,
}

impl ResolverParamsJsonCodec {
    pub fn new() -> Self {
        Self { encoder: ObjectMapper::new()::configure(MapperFeature::sort_properties_alphabetically, true), encoder_writer: self.encoder.writer_with_default_pretty_printer(), decoder: todo!("derive property at Kotlin line 30") }
    }

    pub fn encode(&self, descriptor_file: PerSourceDescriptorFile) -> String {
        return self.encoder_writer.write_value_as_string(descriptor_file) + TRAILING_NEWLINE;
    }

    pub fn decode(&self, json: String) -> PerSourceDescriptorFile {
        return self.decoder.read_value(json, todo!("translate ClassLiteralExpression at Kotlin line 40").java);
    }
}

pub struct ResolverParamsJsonCodec_Companion {
    pub trailing_newline: String,
}

impl ResolverParamsJsonCodec_Companion {
    pub fn new() -> Self {
        Self { trailing_newline: "\n".to_owned() }
    }
}
