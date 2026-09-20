use std::io::Cursor;

use vd_shared_utils::class_loader::Resource;

use crate::input_stream_source::InputStreamSource;

fn read(source: &InputStreamSource) -> String {
    let mut text = String::new();
    source.open_stream().unwrap().read_to_string(&mut text).unwrap();
    text
}

#[test]
fn from_string_can_be_opened_repeatedly_and_does_not_show_its_content() {
    let source = InputStreamSource::from_string("café", "inline");
    assert_eq!("café", read(&source));
    assert_eq!("café", read(&source));
    assert_eq!("InputStreamSource from string named 'inline'", source.to_string());
}

#[test]
fn from_file_opens_and_identifies_the_file() {
    let file = std::env::temp_dir().join(format!("vd_service_api_{}.json", uuid::Uuid::new_v4()));
    std::fs::write(&file, "file-content").unwrap();
    let source = InputStreamSource::from_file(&file);
    let content = read(&source);
    std::fs::remove_file(&file).unwrap();
    assert_eq!("file-content", content);
    assert_eq!(format!("InputStreamSource from file '{}'", file.display()), source.to_string());
    assert!(source.open_stream().is_err(), "the file is gone");
}

#[test]
fn from_resource_identifies_the_url() {
    let resource = Resource { url: "file:/a/tenant.json".into(), content: b"url-content".as_slice().into() };
    let source = InputStreamSource::from_resource(resource);
    assert_eq!("url-content", read(&source));
    assert_eq!("InputStreamSource from URL 'file:/a/tenant.json'", source.to_string());
}

#[test]
fn custom_source_opens_its_stream() {
    let source = InputStreamSource::new("custom", || Ok(Cursor::new("content")));
    assert_eq!("content", read(&source));
    assert_eq!("custom", source.to_string());
}
