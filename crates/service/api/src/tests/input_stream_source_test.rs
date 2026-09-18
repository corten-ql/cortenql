// Draft only. Source core/service/api/src/test/kotlin/viaduct/service/api/spi/InputStreamSourceTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
pub struct InputStreamSourceTest {
    pub temp_dir: File,
}

impl InputStreamSourceTest {
    pub fn new() -> Self {
        Self { temp_dir: todo!("derive property at Kotlin line 12") }
    }

    pub fn from_string_opens_a_stream_with_the_configured_charset_and_name(&self) {
        let source = InputStreamSource::from_string("cafe".to_owned(), "inline".to_owned(), StandardCharsets::utf_16);
        assert_eq!("cafe".to_owned(), source.open_stream().todo!("translate CallExpression at Kotlin line 23"));
        assert_eq!("InputStreamSource from string named 'inline'".to_owned(), source.to_string());
    }

    pub fn from_string_does_not_include_content_in_to_string(&self) {
        let content = "a".to_owned().repeat(81);
        let source = InputStreamSource::from_string(content, "long-inline".to_owned());
        assert_eq!(content, source.open_stream().todo!("translate CallExpression at Kotlin line 32"));
        assert_eq!("InputStreamSource from string named 'long-inline'".to_owned(), source.to_string());
    }

    pub fn from_file_opens_file_stream_and_identifies_file(&self) {
        let file = File::new(self.temp_dir, "tenant.json".to_owned())::todo!("translate CallExpression at Kotlin line 38");
        let source = InputStreamSource::from_file(file);
        assert_eq!("file-content".to_owned(), source.open_stream().todo!("translate CallExpression at Kotlin line 41"));
        assert_eq!(format!("InputStreamSource from file '{}'", file), source.to_string());
    }

    pub fn from_url_opens_url_stream_and_identifies_url(&self) {
        let file = File::new(self.temp_dir, "url-tenant.json".to_owned())::todo!("translate CallExpression at Kotlin line 47");
        let url = file.to_uri().to_url();
        let source = InputStreamSource::from_url(url);
        assert_eq!("url-content".to_owned(), source.open_stream().todo!("translate CallExpression at Kotlin line 51"));
        assert_eq!(format!("InputStreamSource from URL '{}'", url), source.to_string());
    }

    pub fn fun_interface_source_opens_stream(&self) {
        let source = todo!("translate CallExpression at Kotlin line 57");
        assert_eq!("content".to_owned(), source.open_stream().todo!("translate CallExpression at Kotlin line 59"));
        assert!(source.to_string().is_not_blank());
    }
}
