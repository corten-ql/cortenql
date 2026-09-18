// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/util/ZipUtil.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
pub struct ZipUtil {

}

impl ZipUtil {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn list_top_down_files(&self) -> Vec<File> { Files::walk(to_path())::map(todo!("translate CallableReferenceExpression at Kotlin line 12"))::collect(Collectors::to_list()) }

    pub fn zip_and_write_children(&self, source: File) -> Inferred { zip_and_write_directories(source.name, source) }

    pub fn zip_and_write_children_as_root(&self, source: File) {
        ZipOutputStream::new(output_stream())::todo!("translate CallExpression at Kotlin line 20");
    }

    pub fn zip_and_write_directories(&self, sources: Option<File>) -> Inferred { zip_and_write_directories("".to_owned(), sources) }

    pub fn zip_and_write_directories(&self, strip_prefix: String, sources: Option<File>) {
        ZipOutputStream::new(output_stream())::todo!("translate CallExpression at Kotlin line 49");
    }

    fn add_zip_entry(&self, zip_path: String, source_file: File) {
        if source_file.is_directory {
            let entry = ZipEntry::new(format!("{}/", zip_path));
            zero_out_timestamps(entry);
            put_next_entry(entry);
        } else {
            let entry = ZipEntry::new(zip_path);
            zero_out_timestamps(entry);
            put_next_entry(entry);
            Files::copy(source_file.to_path(), self);
        };
        close_entry();
    }

    fn zero_out_timestamps(&self, entry: ZipEntry) {
        entry.last_access_time = FileTime::from_millis(0);
        entry.last_modified_time = FileTime::from_millis(0);
    }
}
