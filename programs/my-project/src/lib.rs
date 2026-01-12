use anchor_lang::prelude::*;

declare_id!("9zUUWz2hempmxCtcJyN98CSMVMWfU4JJJJj64KT6P57u");

#[program]
pub mod my_project {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
