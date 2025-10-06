use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "create-vite-rs")]
#[command(version)]
#[command(about = "Create a new Vite project",long_about = None)]
#[command(after_help = include_str!("../HELP.txt"))]
pub struct Cli {
    pub project_name: Option<String>,

    #[arg(short, long)]
    pub template: Option<String>,

    #[arg(long)]
    pub overwrite: bool,

    #[arg(short, long)]
    pub immediate: Option<bool>,

    #[arg(long)]
    pub interactive: Option<bool>,
    // #[arg(short, long)]
    // pub help: bool,
}
