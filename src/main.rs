use reqwest::blocking::get;
use std::error::Error;

#[derive(serde::Deserialize)]
struct Data {
    amount: String,
    base: String,
    currency: String,
}

#[derive(serde::Deserialize)]
struct ApiResponse {
    data: Data,
}
fn main() -> Result<(), Box<dyn Error>> {
    let url = "https://api.coinbase.com/v2/prices/BTC-USD/spot";

    // make the request
    let response = get(url)?.json::<ApiResponse>()?;
    // Print BTC price
    println!(
        "1 {} = {} {}",
        response.data.base, response.data.amount, response.data.currency
    );

    Ok(())
}
