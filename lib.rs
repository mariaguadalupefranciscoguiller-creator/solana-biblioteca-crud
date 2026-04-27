use anchor_lang::prelude::*;

// DOCUMENTACIÓN DEL PROYECTO:
// Este programa es un sistema de Gestión de Biblioteca (CRUD).
// Utiliza PDAs (Program Derived Addresses) para que cada usuario tenga su propia cuenta.
// Funciones: Crear biblioteca, agregar libros, cambiar disponibilidad y cerrar cuenta.

// Esta ID se actualizará automáticamente cuando el estudiante logre el Deploy exitoso.
declare_id!("AAdDr78Sup4xZ1wxmMdBkiF8xYSmHBMPSNcAwF1HRCFr");

#[program]
pub mod biblioteca_crud {
    use super::*;

    // CREATE: Inicializa la biblioteca en la blockchain.
    // Se usa una PDA vinculada a la llave del dueño para que sea única.
    pub fn crear_biblioteca(ctx: Context<NuevaBiblioteca>, nombre: String) -> Result<()> {
        let biblioteca = &mut ctx.accounts.biblioteca;
        // Usamos .clone() para que 'nombre' pueda usarse también en el msg! de abajo
        biblioteca.nombre = nombre.clone();
        biblioteca.owner = *ctx.accounts.owner.key;
        msg!("Evento: Biblioteca '{}' creada con éxito", nombre);
        Ok(())
    }

    // UPDATE: Agrega un nuevo registro de libro a la lista.
    pub fn agregar_libro(ctx: Context<OperarLibro>, nombre: String, paginas: u16) -> Result<()> {
        let biblioteca = &mut ctx.accounts.biblioteca;
        let nuevo_libro = Libro {
            nombre,
            paginas,
            disponible: true,
        };
        biblioteca.libros.push(nuevo_libro);
        msg!("Evento: Libro añadido correctamente");
        Ok(())
    }

    // UPDATE: Modifica si un libro está disponible o prestado.
    pub fn cambiar_disponibilidad(ctx: Context<OperarLibro>, indice: u8) -> Result<()> {
        let biblioteca = &mut ctx.accounts.biblioteca;
        if (indice as usize) < biblioteca.libros.len() {
            biblioteca.libros[indice as usize].disponible = !biblioteca.libros[indice as usize].disponible;
            msg!("Evento: Estado de disponibilidad actualizado");
        }
        Ok(())
    }

    // DELETE: Elimina la cuenta y devuelve los SOL de la renta al dueño.
    pub fn cerrar_biblioteca(_ctx: Context<CerrarBiblioteca>) -> Result<()> {
        msg!("Evento: Cuenta cerrada. SOL devueltos al dueño.");
        Ok(())
    }
}

// ESTRUCTURAS DE DATOS Y VALIDACIONES (PDA)

#[derive(Accounts)]
pub struct NuevaBiblioteca<'info> {
    #[account(
        init, 
        payer = owner, 
        space = 8 + Biblioteca::INIT_SPACE, 
        seeds = [b"biblioteca", owner.key().as_ref()], 
        bump
    )]
    pub biblioteca: Account<'info, Biblioteca>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct OperarLibro<'info> {
    #[account(mut, seeds = [b"biblioteca", owner.key().as_ref()], bump)]
    pub biblioteca: Account<'info, Biblioteca>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct CerrarBiblioteca<'info> {
    #[account(
        mut, 
        close = owner, 
        seeds = [b"biblioteca", owner.key().as_ref()], 
        bump
    )]
    pub biblioteca: Account<'info, Biblioteca>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

// DEFINICIÓN DE LOS DATOS (ESTADO)

#[account]
#[derive(InitSpace)] 
pub struct Biblioteca {
    #[max_len(40)] 
    pub nombre: String,
    pub owner: Pubkey,
    #[max_len(10)] 
    pub libros: Vec<Libro>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct Libro {
    #[max_len(40)]
    pub nombre: String,
    pub paginas: u16,
    pub disponible: bool,
}
