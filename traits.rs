use ink::prelude::vec::Vec;
use ink::env::Balance;


#[ink::error]
pub enum FactoryError {
    NotOwner,
    ContractPaused,
    InstantiationFailed,
}

pub type Result<T> = core::result::Result<T, FactoryError>;

#[ink::trait_definition]
pub trait Factory {
    #[ink(message)]
    fn create_token(&mut self, initial_supply: Balance) -> Result<()>;
    #[ink(message)]
    fn list_tokens(&self) -> Result<Vec<ink::Address>>;
}

#[ink::trait_definition]
pub trait Pausable {
    #[ink(message)]
    fn pause(&mut self) -> Result<()>;
    #[ink(message)]
    fn unpause(&mut self) -> Result<()>;
    #[ink(message)]
    fn check_paused(&self) -> Result<()>;
}

#[ink::trait_definition]
pub trait Ownable {
    #[ink(message)]
    fn owner(&self) -> ink::Address;
    #[ink(message)]
    fn transfer_ownership(&mut self, new_owner: ink::Address) -> Result<()>;
    #[ink(message)]
    fn check_owner(&self) -> Result<()>;
}