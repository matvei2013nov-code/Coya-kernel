use std::env;
use std::fs;
use std::path::Path;

fn main() {
    // Передаём дату сборки в код
    let build_date = chrono_now();
    println!("cargo:rustc-env=BUILD_DATE={}", build_date);
    
    // Компиляция ассемблерных файлов для целевой архитектуры
    let target = env::var("TARGET").unwrap_or_default();
    
    if target.contains("aarch64") {
        cc::Build::new()
            .file("src/arch/aarch64/boot.s")
            .file("src/arch/aarch64/exceptions.s")
            .compile("arch_aarch64");
    } else if target.contains("x86_64") {
        cc::Build::new()
            .file("src/arch/x86_64/boot.s")
            .compile("arch_x86_64");
    }
    
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=linker.ld");
}

fn chrono_now() -> String {
    // Простая дата без внешних зависимостей
    "2026-12-22".to_string()
}