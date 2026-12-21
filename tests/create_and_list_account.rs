use buckme::domain::{self, repository::Repository, service::Service};
use ulid::Ulid;

#[tokio::test]
async fn create_and_list_account() -> Result<(), String> {
    //     let repo = Repository::new_in_memory().await?;
    //     let services = Service::new(repo)?;
    //
    //     let sender_id = Ulid::from_string("01M9KD2FRDZZTMXN13F63AHHZR").unwrap();
    //     let recipient_id = Ulid::from_string("01M9KD2WK9J2EWPCRW8H8PE2PK").unwrap();
    //     let sender_acc = services.get_account_by_id(sender_id).await?.unwrap();
    //     let recipient_acc = services.get_account_by_id(recipient_id).await?.unwrap();
    //     sender_acc.balance()
    //
    //     services.transfer(from_acc, to_acc, amount)
    //
    Ok(())
}
