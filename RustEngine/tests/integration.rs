use loom_engine::{init, markdown, search, storage, LoomConfig};
use std::path::Path;

fn setup_temp() -> (LoomConfig, tempfile::TempDir) {
    let dir = tempfile::TempDir::new().unwrap();
    let config = LoomConfig {
        data_dir: dir.path().to_path_buf(),
        ..Default::default()
    };
    (config, dir)
}

#[test]
fn test_full_workflow() {
    let (config, _dir) = setup_temp();
    init(config.clone()).unwrap();

    let store = storage::Storage::open(&config.data_dir).unwrap();

    let page = store.create_page("Test Page", &storage::PageType::Document, None).unwrap();
    assert!(!page.id.is_empty());

    store.update_page_content(&page.id, "Hello from Rust engine!").unwrap();
    let fetched = store.get_page(&page.id).unwrap().unwrap();
    assert_eq!(fetched.content, "Hello from Rust engine!");

    let md = store.export_page_to_markdown(&page.id).unwrap();
    assert!(md.contains("# Test Page"));
}

#[test]
fn test_search_workflow() {
    let (config, dir) = setup_temp();
    init(config).unwrap();

    let pages_dir = dir.path().join("pages");
    std::fs::create_dir_all(&pages_dir).unwrap();
    std::fs::write(pages_dir.join("doc1.md"), "Rust programming guide").unwrap();
    std::fs::write(pages_dir.join("doc2.md"), "SwiftUI tutorial").unwrap();

    let query = search::SearchQuery {
        pattern: "Rust".to_string(),
        ..Default::default()
    };

    let results = search::SearchEngine::search(dir.path(), &query).unwrap();
    assert_eq!(results.len(), 1);
    assert!(results[0].path.contains("doc1"));
}

#[test]
fn test_markdown_roundtrip() {
    let md = "# Title\n\nHello world\n\n- item 1\n- item 2\n";
    let blocks = markdown::MarkdownParser::parse_to_blocks(md);
    let rendered = markdown::MarkdownParser::blocks_to_markdown(&blocks);
    assert!(rendered.contains("# Title"));
    assert!(rendered.contains("Hello world"));
}

#[test]
fn test_storage_search() {
    let (config, _dir) = setup_temp();
    init(config.clone()).unwrap();

    let store = storage::Storage::open(&config.data_dir).unwrap();
    let page = store.create_page("Rust Notes", &storage::PageType::Document, None).unwrap();
    store.update_page_content(&page.id, "Learning Rust ownership and borrowing").unwrap();

    let results = store.search_pages("borrowing").unwrap();
    assert!(!results.is_empty());
}

#[test]
fn test_nested_page_hierarchy() {
    let (config, _dir) = setup_temp();
    init(config.clone()).unwrap();

    let store = storage::Storage::open(&config.data_dir).unwrap();

    let root = store.create_page("Root", &storage::PageType::Document, None).unwrap();
    let child1 = store.create_page("Child 1", &storage::PageType::Document, Some(&root.id)).unwrap();
    let child2 = store.create_page("Child 2", &storage::PageType::Document, Some(&root.id)).unwrap();

    let children = store.list_pages(Some(&root.id)).unwrap();
    assert_eq!(children.len(), 2);
}
