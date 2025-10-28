use clap::{Arg, Command};
use std::error::Error;
use tokio;

// data strcutures for the data and api response
#[derive(serde::Deserialize)]
struct PriceData {
    amount: String,
    base: String,
    currency: String,
}

#[derive(serde::Deserialize)]
struct ApiResponse {
    data: PriceData,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // create Command object to match args
    let matches = Command::new("Crypto Price Fetcher Using CLI")
        .version("0.0")
        .author("Dinesh <you@example.com>")
        .about("Fetches live crypto prices from Coinbase")
        .arg(
            Arg::new("symbols")
                .help("Symbols to fetch (e.g., BTC-USD ETH-USD)")
                .num_args(0..),
        )
        .arg(
            Arg::new("list")
                .long("list")
                .help("Show supported popular symbols")
                .action(clap::ArgAction::SetTrue),
        )
        .get_matches();

    // parse the args
    if matches.get_flag("list") {
        println!("Supported symbols:");
        println!("BTC-USD, ETH-USD, LTC-USD, DOGE-USD, ADA-USD, SOL-USD, XRP-USD");
        return Ok(());
    }

    // turn the args in to data strcture

    let symbols: Vec<String> = matches
        .get_many::<String>("symbols")
        .map(|vals| vals.map(|v| v.to_uppercase()).collect())
        .unwrap_or_else(|| vec!["BTC-USD".into(), "ETH-USD".into()]);

    //  make the get request

    // display data back to Command line

    for symbol in symbols {
        match fetch_price(&symbol).await {
            Ok(price) => println!("{symbol}: ${}", price),
            Err(e) => eprintln!("Failed to fetch {symbol}: {e}"),
        }
    }

    Ok(())
}

async fn fetch_price(symbol: &str) -> Result<String, Box<dyn Error>> {
    let url = format!("https://api.coinbase.com/v2/prices/{}/spot", symbol);
    let resp = reqwest::get(&url).await?.json::<ApiResponse>().await?;
    Ok(resp.data.amount)
}
