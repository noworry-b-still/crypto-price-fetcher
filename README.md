# Crypto Price Fetcher CLI

A simple command-line tool written in Rust to fetch **live cryptocurrency prices** from Coinbase. Built using [`clap`](https://docs.rs/clap/) for argument parsing and [`reqwest`](https://docs.rs/reqwest/) for HTTP requests.

---

## Features

* Fetch live prices for popular cryptocurrencies.
* Specify multiple symbols at once (e.g., `BTC-USD`, `ETH-USD`).
* List supported popular symbols with a flag.
* Default symbols: `BTC-USD` and `ETH-USD`.

---

## Installation

1. Ensure you have Rust installed: [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install)
2. Clone this repository:

    ```bash
    git clone <repo_url>
    cd crypto-price-fetcher
    ```

3. Build the project:

    ```bash
    cargo build --release
    ```

4. Run:

    ```bash
    cargo run -- [symbols]
    ```

---

## Usage

### Fetch default symbols

```bash
cargo run
```

**Output:**

```
BTC-USD: $27643.12
ETH-USD: $1820.45
```

### Fetch specific symbols

```bash
cargo run -- BTC-USD DOGE-USD ADA-USD
```

**Output:**

```
BTC-USD: $27643.12
DOGE-USD: $0.067
ADA-USD: $0.34
```

### List supported symbols

```bash
cargo run -- --list
```

**Output:**

```
Supported symbols:
BTC-USD, ETH-USD, LTC-USD, DOGE-USD, ADA-USD, SOL-USD, XRP-USD
```

---

## Code Example

```rust
use clap::{Arg, Command};
use std::error::Error;
use tokio;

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

    if matches.get_flag("list") {
        println!("Supported symbols:");
        println!("BTC-USD, ETH-USD, LTC-USD, DOGE-USD, ADA-USD, SOL-USD, XRP-USD");
        return Ok(());
    }

    let symbols: Vec<String> = matches
        .get_many::<String>("symbols")
        .map(|vals| vals.map(|v| v.to_uppercase()).collect())
        .unwrap_or_else(|| vec!["BTC-USD".into(), "ETH-USD".into()]);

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
```

---

## Dependencies

* [clap](https://docs.rs/clap/) – for CLI argument parsing
* [tokio](https://docs.rs/tokio/) – for async runtime
* [reqwest](https://docs.rs/reqwest/) – for HTTP requests
* [serde](https://docs.rs/serde/) – for JSON deserialization
* [serde_json](https://docs.rs/serde_json/) – for parsing JSON

---

## Author

**Dinesh Pandikona** – [gmail](mailto:neupersonalusage@gmail.com)

---

## License

This project is licensed under the [MIT License](https://opensource.org/licenses/MIT).
