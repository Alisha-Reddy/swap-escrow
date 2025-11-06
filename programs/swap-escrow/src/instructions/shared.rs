use anchor_lang::prelude::*;
use anchor_spl::{token_2022::transfer_checked, token_interface::{Mint, TokenAccount, TokenInterface, TransferChecked}};

// 'info is a Rust lifetime annotation ensuring all these references live long enough during the transaction.
pub fn transfer_tokens<'info> (
    from: &InterfaceAccount<'info, TokenAccount>,
    to: &InterfaceAccount<'info, TokenAccount>,
    amount: &u64,
    mint: &InterfaceAccount<'info, Mint>, //The mint account describing the token type.
    authority: &Signer<'info>,
    token_program: &Interface<'info, TokenInterface>
) -> Result<()> {
    let transfer_accounts_options = TransferChecked { //Creates a struct describing all accounts involved in the transfer.
        from: from.to_account_info(), //to_account_info() converts the typed accounts into the generic format required by the token program.
        mint: mint.to_account_info(),
        to: to.to_account_info(),
        authority: authority.to_account_info()
    };

    let cpi_context = CpiContext::new( //Constructs the context that links the token program with the transfer accounts. CPI means calling another on-chain program (the SPL Token program) from this program.
        token_program.to_account_info(),
        transfer_accounts_options
    );

    transfer_checked(cpi_context, *amount, mint.decimals) //Performing the token transfer
}