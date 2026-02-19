pub use clap::Parser;

#[cfg(test)]
mod tests;

pub mod functions;
pub mod hashing;
pub mod init;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
#[command(group(
    clap::ArgGroup::new("input")
        .required(true)
        .args(["string", "path"])
))]
pub struct Args {
    #[arg(short, long)]
    pub function: functions::HashFunction,
    #[arg(short, long)]
    pub string: Option<String>,
    #[arg(short, long)]
    pub path: Option<String>,
}
