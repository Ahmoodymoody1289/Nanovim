mod editor;
mod syntax;

fn main() -> std::io::Result<()> {
    editor::run_editor()?;
    Ok(())
}
