//! Интеграционные тесты парсера манифеста

use coya_kernel::manifest::ManifestParser;

#[test]
fn test_full_manifest() {
    let content = r#"
[os]
name = "TestOS"
version = "1.0.0"
author = "Tester"

[boot]
kernel = "coya-kernel.bin"
entry = "src/main.coya"

[resources]
images = "resources/images/"
sounds = "resources/sounds/"

[apps]
preinstalled = ["app1.coya", "app2.coya"]
"#;
    
    let mut parser = ManifestParser::new(content);
    let manifest = parser.parse().unwrap();
    
    assert_eq!(manifest.name, "TestOS");
    assert_eq!(manifest.version, "1.0.0");
    assert_eq!(manifest.entry_point, "src/main.coya");
    assert_eq!(manifest.apps.preinstalled.len(), 2);
}

#[test]
fn test_comments_ignored() {
    let content = r#"
# Это комментарий
[os]
name = "Test" # inline
version = "1.0"

[boot]
entry = "main.coya"
"#;
    
    let mut parser = ManifestParser::new(content);
    let manifest = parser.parse().unwrap();
    assert_eq!(manifest.name, "Test");
}