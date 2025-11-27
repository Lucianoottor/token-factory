#![cfg_attr(not(feature = "std"), no_std, no_main)]

pub mod traits;

#[ink::contract]
mod TokenFactory {

    use crate::traits::{Factory, Ownable, Pausable, FactoryError, Result};
    use ink::storage::StorageVec;
    use ink::prelude::vec::Vec;
    use SimpleToken::SimpleTokenRef;

    #[ink(storage)]
    pub struct TokenFactory {
        token_code_hash: ink::H256,
        children: StorageVec<ink::Address>,
        owner: ink::Address,
        pause: bool,
    }

    impl TokenFactory {
        #[ink(constructor)]
        pub fn new(token_code_hash: ink::H256) -> Self {
            let caller = Self::env().caller();
            Self {
                token_code_hash,
                children: StorageVec::new(),
                owner: caller,
                pause: false
            }
        }
    }

    impl Ownable for TokenFactory {
        #[ink(message)]
        fn owner(&self) -> ink::Address {
            self.owner
        }

        #[ink(message)]
        fn transfer_ownership(&mut self, new_owner: ink::Address) -> Result<()> {
            self.check_paused()?;
            self.check_owner()?;
            self.owner = new_owner;
            Ok(())
        }

        #[ink(message)]
        fn check_owner(&self) -> Result<()> {
            if self.env().caller() != self.owner {
                return Err(FactoryError::NotOwner);
            }
            Ok(())
        }
    }

    impl Pausable for TokenFactory {
        #[ink(message)]
        fn pause(&mut self) -> Result<()> {
            self.check_owner()?;
            self.pause = true;
            Ok(())
        }

        #[ink(message)]
        fn unpause(&mut self) -> Result<()> {
            self.check_owner()?;
            self.pause = false;
            Ok(())
        }

        #[ink(message)]
        fn check_paused(&self) -> Result<()> {
            if self.pause {
                return Err(FactoryError::ContractPaused);
            }
            Ok(())
        }
    }

    impl Factory for TokenFactory {
        #[ink(message)]
        fn create_token(&mut self, initial_supply: Balance) -> Result<()> {
            self.check_paused()?;
            self.check_owner()?;

            let token_instance = SimpleTokenRef::new(initial_supply)
                .code_hash(self.token_code_hash)
                .salt_bytes(None)
                .instantiate();

            let token_address = ink::ToAddr::to_addr(&token_instance);
            self.children.push(&token_address);

            Ok(())
        }

        #[ink(message)]
        fn list_tokens(&self) -> Result<Vec<ink::Address>> {
            self.check_paused()?;
            self.check_owner()?;

            let mut tokens = Vec::new();
            for i in 0..self.children.len() {
                tokens.push(self.children.get(i).unwrap());
            }
            Ok(tokens)
        }
    }
}