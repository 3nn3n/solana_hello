use solana_program:: {
    account_info:: AccountInfo,
    pubkey:: Pubkey,
    entrypoint:: ProgramResult,
    entrypoint,
    msg,

};

entrypoint!(first_program);

pub fn first_program(
    program_id: &Pubkey,
    _accounts: &[AccountInfo],
    instruction_data: &[u8],

) -> ProgramResult {

    msg!("This is my first solana program...");
    msg!("Program Id: {:?}", program_id);
    msg!("Instruction Data: {:?}", instruction_data);
    Ok(())
}

