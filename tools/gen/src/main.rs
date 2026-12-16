use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    match gen::generate() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
