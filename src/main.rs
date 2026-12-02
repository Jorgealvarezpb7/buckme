use axum::{Router, extract::Path, routing::get};

use crate::ledger::Ledger;
mod ledger;
mod store;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/d/{acc_id}/{amount}", get(deposit))
        .route("/w/{acc_id}/{amount}", get(withdraw))
        .route("/t/{to_acc}/{from_acc}/{amount}", get(transfer));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn deposit(Path((acc_id, amount)): Path<(i32, f64)>) {
    let mut ledger = Ledger::new().unwrap();
    ledger.deposit(acc_id, amount).unwrap();
}

async fn withdraw(Path((acc_id, amount)): Path<(i32, f64)>) {
    let mut ledger = Ledger::new().unwrap();
    ledger.withdraw(acc_id, amount).unwrap();
}

async fn transfer(Path((from_acc, to_acc, amount)): Path<(i32, i32, f64)>) {
    let mut ledger = Ledger::new().unwrap();
    ledger.transfer((from_acc, to_acc), amount).unwrap();
}
