#[cfg(feature = "gui")]
use rbx_editor::run_gui;

fn main() {
    #[cfg(feature = "gui")]
    {
        if let Err(e) = run_gui() {
            eprintln!("RustStudio Editor error: {e}");
        }
    }
    #[cfg(not(feature = "gui"))]
    {
        eprintln!("RustStudio Editor compiled without GUI support ('gui' feature disabled).");
        eprintln!("Build with `cargo check --features gui` or `cargo run --features gui` on desktop.");
    }
}
