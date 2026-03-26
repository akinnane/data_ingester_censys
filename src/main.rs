use std::sync::Arc;

use data_ingester_censys::{DummySplunk, entrypoint};

#[tokio::main]
async fn main() {
    let (tx, mut rx) = tokio::sync::mpsc::channel(100);
    let (_tx_fake, rx_fake) = tokio::sync::mpsc::channel(100);

    let splunk = Arc::new(DummySplunk { tx, rx: rx_fake });

    tokio::spawn(entrypoint(
        "id".to_string(),
        "secret".to_string(),
        splunk.clone(),
    ));

    while let Some(hec_event) = rx.recv().await {
        dbg!(hec_event);
    }
}
