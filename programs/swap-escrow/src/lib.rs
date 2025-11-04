pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("GtKs4SSq9ywwicScmVssk5Sv1YbZpLVwBj5Sz5kbTyuD");

#[program]
pub mod swap_escrow {
    use super::*;

    pub fn make_offer(context: Context<MakeOffer>) -> Result<()> {
        instructions::make_offer::send_offered_to_vault()?;
        instructions::make_offer::save_offer()
    }
}
