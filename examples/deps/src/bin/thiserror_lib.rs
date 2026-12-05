use thiserror::Error;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("item {0} not found")]
    NotFound(u32),
    #[error("quantity must be positive, got {qty}")]
    BadQuantity { qty: i32 },
    #[error("could not parse the price")]
    Price(#[from] std::num::ParseFloatError), // From impl and source() generated
    #[error(transparent)]
    Io(#[from] std::io::Error), // forwards Display and source to the inner error
}

fn add(id: u32, qty: i32, price: &str) -> Result<f64, StoreError> {
    if id > 100 {
        return Err(StoreError::NotFound(id));
    }
    if qty <= 0 {
        return Err(StoreError::BadQuantity { qty });
    }
    let unit: f64 = price.parse()?; // ParseFloatError -> StoreError::Price
    Ok(unit * qty as f64)
}

fn main() {
    for (id, qty, price) in [(1, 2, "3.5"), (500, 1, "1"), (2, 0, "1"), (3, 1, "cheap")] {
        match add(id, qty, price) {
            Ok(total) => println!("total {total}"),
            Err(e) => {
                let source = std::error::Error::source(&e).map(|s| s.to_string());
                println!("{e} (source: {source:?})");
            }
        }
    }
    println!("as anyhow: {}", app().unwrap_err());
}

fn app() -> anyhow::Result<f64> {
    Ok(add(500, 1, "1")?) // libraries use thiserror, applications wrap with anyhow
}
