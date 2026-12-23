use std::process::ExitCode;

fn main() -> ExitCode {
    c_headless::configure().run()
}
