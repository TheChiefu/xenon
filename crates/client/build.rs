//! Compiles the `.slint` UI files into Rust code before the client builds

use std::collections::HashMap;
use std::path::PathBuf;

const MAIN_UI: &str = "ui/app.slint";
const ASSETS_LIBRARY: &str = "assets";
const ASSETS_DIR: &str = "../../assets";
const TRANSLATIONS_DIR: &str = "translations";

fn main() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let assets = manifest.join(ASSETS_DIR);
    let library_paths = HashMap::from([(ASSETS_LIBRARY.to_string(), assets)]);

    let config = slint_build::CompilerConfiguration::new()
        .with_library_paths(library_paths)
        .with_bundled_translations(manifest.join(TRANSLATIONS_DIR))
        .with_default_translation_context(slint_build::DefaultTranslationContext::None);
    slint_build::compile_with_config(MAIN_UI, config).expect("ui/app.slint should compile");
}
