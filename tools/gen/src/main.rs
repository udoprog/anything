use std::process::ExitCode;

fn main() -> ExitCode {
    match gen::generate() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
