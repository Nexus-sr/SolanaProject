use anchor_lang::prelude::*;

declare_id!("");

#[program]
pub mod gestion_gimnasio {
    use super::*;

    pub fn crear_gimnasio(ctx: Context<NuevoGimnasio>, nombre_gym: String) -> Result<()> {
        let gimnasio = &mut ctx.accounts.gimnasio;
        gimnasio.owner = ctx.accounts.owner.key();
        gimnasio.nombre_gym = nombre_gym;
        gimnasio.membresias = Vec::new();
        Ok(())
    }

    pub fn crear_membresia(ctx: Context<AgregarMembresia>, tipo: String, costo: u64) -> Result<()> {
        let membresia = &mut ctx.accounts.membresia;
        let gimnasio = &mut ctx.accounts.gimnasio;

        membresia.tipo = tipo;
        membresia.costo = costo;
        membresia.gimnasio = gimnasio.key();
        membresia.activa = false;

        gimnasio.membresias.push(membresia.key());

        Ok(())
    }

    pub fn eliminar_membresia(ctx: Context<EliminarMembresia>) -> Result<()> {
        let gimnasio = &mut ctx.accounts.gimnasio;
        let membresia_key = ctx.accounts.membresia.key();

        gimnasio.membresias.retain(|&x| x != membresia_key);

        Ok(())
    }

    pub fn comprar_membresia(ctx: Context<PagarMembresia>) -> Result<()> {
        let membresia = &mut ctx.accounts.membresia;

        require!(!membresia.activa, Errores::MembresiaYaActiva);
        require!(
            membresia.gimnasio == ctx.accounts.gimnasio.key(),
            Errores::MembresiaNoPertenece
        );
        require!(
            ctx.accounts.owner.key() == ctx.accounts.gimnasio.owner,
            Errores::NoEresElOwner
        );

        let monto = membresia.costo;

        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.cliente.key(),
            &ctx.accounts.owner.key(),
            monto,
        );

        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.cliente.to_account_info(),
                ctx.accounts.owner.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;

        membresia.activa = true;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct NuevoGimnasio<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = 8 + 32 + 64 + 324,
        seeds = [b"gimnasio", owner.key().as_ref()],
        bump
    )]
    pub gimnasio: Account<'info, Gimnasio>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AgregarMembresia<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        constraint = gimnasio.owner == owner.key() @ Errores::NoEresElOwner
    )]
    pub gimnasio: Account<'info, Gimnasio>,

    #[account(
        init,
        payer = owner,
        space = 8 + 64 + 8 + 32 + 1,
    )]
    pub membresia: Account<'info, Membresia>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct EliminarMembresia<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        close = owner, 
        constraint = membresia.gimnasio == gimnasio.key() @ Errores::MembresiaNoPertenece,
        constraint = gimnasio.owner == owner.key() @ Errores::NoEresElOwner
    )]
    pub membresia: Account<'info, Membresia>,

    #[account(mut)]
    pub gimnasio: Account<'info, Gimnasio>,
}

#[derive(Accounts)]
pub struct PagarMembresia<'info> {
    #[account(mut)]
    pub cliente: Signer<'info>,

    #[account(mut)]
    pub owner: AccountInfo<'info>,

    #[account(mut)]
    pub membresia: Account<'info, Membresia>,

    pub gimnasio: Account<'info, Gimnasio>,

    pub system_program: Program<'info, System>,
}

#[account]
pub struct Gimnasio {
    pub owner: Pubkey,
    pub nombre_gym: String,
    pub membresias: Vec<Pubkey>,
}

#[account]
pub struct Membresia {
    pub tipo: String,
    pub costo: u64,
    pub gimnasio: Pubkey,
    pub activa: bool,
}

#[error_code]
pub enum Errores {
    #[msg("No eres el dueño de este gimnasio")]
    NoEresElOwner,
    #[msg("Esta membresía no pertenece a este gimnasio")]
    MembresiaNoPertenece,
    #[msg("La membresía ya se encuentra activa")]
    MembresiaYaActiva,
}
