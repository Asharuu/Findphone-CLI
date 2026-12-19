#[tokio::main]
async fn main() {
    if let Err(err) = findphone::cli::run().await {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}
