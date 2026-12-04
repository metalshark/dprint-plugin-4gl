use xtask_codegen::{
    Result, TaskCommand, generate_ast, generate_formatters, project_root, pushd, task_command,
};

fn main() -> Result<()> {
    let _d = pushd(project_root());
    let result = task_command().fallback_to_usage().run();

    match result {
        TaskCommand::Formatter => {
            generate_formatters();
        }
        TaskCommand::Grammar => {
            generate_ast()?;
        }
    }

    Ok(())
}
