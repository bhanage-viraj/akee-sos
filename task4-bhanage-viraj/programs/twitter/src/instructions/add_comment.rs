//-------------------------------------------------------------------------------
///
/// TASK: Implement the add comment functionality for the Twitter program
/// 
/// Requirements:
/// - Validate that comment content doesn't exceed maximum length
/// - Initialize a new comment account with proper PDA seeds
/// - Set comment fields: content, author, parent tweet, and bump
/// - Use content hash in PDA seeds for unique comment identification
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use anchor_lang::solana_program::hash::hash;
use anchor_lang::system_program;

use crate::errors::TwitterError;
use crate::states::*;

pub fn add_comment(ctx: Context<AddCommentContext>, comment_content: String) -> Result<()> {
    // TODO: Implement add comment functionality
    if comment_content.as_bytes().len() > COMMENT_LENGTH {
        return Err(TwitterError::CommentTooLong.into());
    }

    // Validate that the provided comment account matches the expected PDA with hash
    let content_hash = hash(comment_content.as_bytes());
    let comment_author_key = ctx.accounts.comment_author.key();
    let tweet_key = ctx.accounts.tweet.key();
    let expected_seeds = &[
        COMMENT_SEED.as_bytes(),
        comment_author_key.as_ref(),
        &content_hash.to_bytes(),
        tweet_key.as_ref(),
    ];
    let (expected_pda, expected_bump) = Pubkey::find_program_address(expected_seeds, ctx.program_id);
    require_keys_eq!(ctx.accounts.comment.key(), expected_pda, TwitterError::InvalidTweet);

    // Create the comment account using invoke_signed
    // Note: If account already exists, system program will return "already in use" error
    let space = 8 + Comment::INIT_SPACE;
    let rent = Rent::get()?;
    let lamports = rent.minimum_balance(space);

    let seeds = &[
        COMMENT_SEED.as_bytes(),
        comment_author_key.as_ref(),
        &content_hash.to_bytes(),
        tweet_key.as_ref(),
        &[expected_bump],
    ];
    let signer_seeds = &[&seeds[..]];

    system_program::create_account(
        CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            system_program::CreateAccount {
                from: ctx.accounts.comment_author.to_account_info(),
                to: ctx.accounts.comment.to_account_info(),
            },
            signer_seeds,
        ),
        lamports,
        space as u64,
        ctx.program_id,
    )?;

    // Initialize the comment data
    let comment_data = Comment {
        comment_author: comment_author_key,
        content: comment_content,
        parent_tweet: tweet_key,
        bump: expected_bump,
    };

    // Serialize and write the account data
    let mut account_data = ctx.accounts.comment.try_borrow_mut_data()?;
    let mut writer: &mut [u8] = &mut account_data;
    comment_data.try_serialize(&mut writer)?;

    Ok(())
}

#[derive(Accounts)]
#[instruction(comment_content: String)]
pub struct AddCommentContext<'info> {
    // TODO: Add required account constraints
    #[account(mut)]
    pub comment_author: Signer<'info>,
    /// CHECK: This account will be manually verified and initialized
    #[account(mut)]
    pub comment: AccountInfo<'info>,
    pub tweet: Account<'info, Tweet>,
    pub system_program: Program<'info, System>,
}
