// Draft only. Source core/service/api/src/main/kotlin/viaduct/service/api/spi/InputStreamSource.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 12
pub trait InputStreamSource {
    fn open_stream(&self) -> InputStream;
}

pub struct InputStreamSource_Companion {

}

impl InputStreamSource_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_url(&self, url: URL) -> InputStreamSource { todo!("translate ObjectLiteralExpression at Kotlin line 20") }

    pub fn from_file(&self, file: File) -> InputStreamSource { todo!("translate ObjectLiteralExpression at Kotlin line 28") }

    pub fn from_string(&self, content: String, name: String, charset: Charset) -> InputStreamSource { todo!("translate ObjectLiteralExpression at Kotlin line 42") }
}
