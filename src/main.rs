use std::sync::Arc;

use axum::{Router, extract::Path, routing::get};
use topcoat::{
    asset::{AssetBundle, RouterBuilderAssetExt},
    router::{RouterBuilderDiscoverExt, module_router, tower::TowerService},
};

use crate::{
    domain::{repository::Repository, service::Service},
    ledger::Ledger,
};
mod domain;
mod ledger;
mod routes;
mod store;
mod ui;

#[tokio::main]
async fn main() {
    let repo = Repository::new().await.unwrap();
    let service = Service::new(repo).unwrap();
    let service = Arc::new(service);
    let topcoat_router = module_router!()
        .discover()
        .with(service)
        .assets(AssetBundle::load().unwrap())
        .build();
    let app = Router::new()
        .route("/d/{acc_id}/{amount}", get(deposit))
        .route("/w/{acc_id}/{amount}", get(withdraw))
        .route("/t/{to_acc}/{from_acc}/{amount}", get(transfer))
        .fallback_service(TowerService::new(topcoat_router));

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
