use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Offer {
    pub id: u64,
    pub maker: PubKey,
    pub token_mint_a: PubKey,
    pub token_mint_b: PubKey,
    pub bump: u8,
} 