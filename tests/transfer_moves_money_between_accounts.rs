use buckme::domain::{repository::Repository, service::Service};
use ulid::Ulid;

#[tokio::test]
async fn transfer_moves_money_between_accounts() -> Result<(), String> {
    let repo = Repository::new_in_memory().await?;
    let services = Service::new(repo)?;

    let sender_id = Ulid::from_string("01M9KD2FRDZZTMXN13F63AHHZR").unwrap();
    let recipient_id = Ulid::from_string("01M9KD2WK9J2EWPCRW8H8PE2PK").unwrap();

    let amount: f64 = 1000.0;
    services.deposit(sender_id, amount).await?;
    let t_amount: f64 = 300.0;

    services.transfer(sender_id, recipient_id, t_amount).await?;
    let sender_acc = services.get_account_by_id(sender_id).await?.unwrap();
    let recipient_acc = services.get_account_by_id(recipient_id).await?.unwrap();

    assert_eq!(sender_acc.balance(), amount - t_amount);
    assert_eq!(recipient_acc.balance(), t_amount);
    Ok(())
}
