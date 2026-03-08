//! Program entrypoint

use {
    crate::processor::Processor,
    trezoa_account_info::AccountInfo,
    trezoa_msg::msg,
    trezoa_program_entrypoint::{entrypoint, ProgramResult},
    trezoa_pubkey::Pubkey,
};

entrypoint!(process_instruction);
fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    if let Err(error) = Processor::process(program_id, accounts, instruction_data) {
        msg!("ERROR: {}", error);
        Err(error)
    } else {
        Ok(())
    }
}
