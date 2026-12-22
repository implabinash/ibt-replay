use clap::Parser;

#[derive(Parser, Debug)]
#[command(version)]
struct Cli {
    file: String,

    #[arg(short, long)]
    port: u32,

    #[arg(short, long, default_value_t = 0.1)]
    speed: f32
}

fn main() {
    let args = Cli::parse();

    println!("{:?}", args);
}
