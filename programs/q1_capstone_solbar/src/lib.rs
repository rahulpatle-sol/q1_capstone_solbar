use anchor_lang::prelude::*;

declare_id!("3bM7xhke4J2vgU8aBMXWs3oJQNoStybBmSvFdJ69XbEg");

#[program]
pub mod q1_capstone_solbar {
    use super::*;

    // 1. Platform ko Initialize karna (Sirf ek baar)
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let state = &mut ctx.accounts.global_state;
        state.admin = ctx.accounts.admin.key();
        state.total_gold_tokenized = 0;
        state.is_paused = false;
        msg!("RWA Gold Platform Initialized. Admin: {:?}", state.admin);
        Ok(())
    }

    // 2. User ko Whitelist mein add karna (Sirf Admin kar sakta hai)
    pub fn add_to_whitelist(ctx: Context<ManageWhitelist>, user_to_verify: Pubkey) -> Result<()> {
        require!(!ctx.accounts.global_state.is_paused, RwaError::PlatformPaused);
        
        let entry = &mut ctx.accounts.whitelist_entry;
        entry.user_wallet = user_to_verify;
        entry.is_active = true;
        
        msg!("User {:?} has been whitelisted!", user_to_verify);
        Ok(())
    }

    // 3. Gold Asset Tokenize karna
    pub fn tokenize_gold(ctx: Context<TokenizeGold>, amount_grams: u64, vault_id: String) -> Result<()> {
        require!(amount_grams > 0, RwaError::InvalidAmount);
        require!(vault_id.len() <= 50, RwaError::VaultIdTooLong);

        let gold_asset = &mut ctx.accounts.gold_asset;
        let global_state = &mut ctx.accounts.global_state;

        gold_asset.owner = ctx.accounts.admin.key();
        gold_asset.amount = amount_grams;
        gold_asset.vault_id = vault_id;
        
        global_state.total_gold_tokenized += amount_grams;

        msg!("Tokenized {}g of gold in vault: {}", amount_grams, gold_asset.vault_id);
        Ok(())
    }
}

// --- DATA STRUCTURES (ACCOUNTS) ---

#[account]
#[derive(InitSpace)] // Isse space calculation automatic ho jayegi
pub struct GlobalState {
    pub admin: Pubkey,
    pub total_gold_tokenized: u64,
    pub is_paused: bool,
}

#[account]
#[derive(InitSpace)]
pub struct WhitelistEntry {
    pub user_wallet: Pubkey,
    pub is_active: bool,
}

#[account]
#[derive(InitSpace)]
pub struct GoldAsset {
    pub owner: Pubkey,
    pub amount: u64,
    #[max_len(50)] // String ke liye length define karni zaroori hai
    pub vault_id: String,
}

// --- CONTEXTS (INSTRUCTIONS) ---

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init, 
        payer = admin, 
        space = 8 + GlobalState::INIT_SPACE
    )]
    pub global_state: Account<'info, GlobalState>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(user_to_verify: Pubkey)]
pub struct ManageWhitelist<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = 8 + WhitelistEntry::INIT_SPACE,
        seeds = [b"whitelist", user_to_verify.as_ref()],
        bump
    )]
    pub whitelist_entry: Account<'info, WhitelistEntry>,
    #[account(has_one = admin @ RwaError::Unauthorized)]
    pub global_state: Account<'info, GlobalState>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct TokenizeGold<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init, 
        payer = admin, 
        space = 8 + GoldAsset::INIT_SPACE
    )]
    pub gold_asset: Account<'info, GoldAsset>,
    #[account(mut, has_one = admin @ RwaError::Unauthorized)]
    pub global_state: Account<'info, GlobalState>,
    pub system_program: Program<'info, System>,
}

// --- CUSTOM ERRORS ---

#[error_code]
pub enum RwaError {
    #[msg("You are not authorized to perform this action.")]
    Unauthorized,
    #[msg("The platform is currently paused.")]
    PlatformPaused,
    #[msg("Amount must be greater than zero.")]
    InvalidAmount,
    #[msg("Vault ID is too long (max 50 characters).")]
    VaultIdTooLong,
}