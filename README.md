Proyecto: Biblioteca CRUD en Solana
Descripción
Este programa es un contrato inteligente (Smart Contract) desarrollado con Rust y Anchor. Permite a los usuarios gestionar una biblioteca personal en la blockchain de Solana.

Funcionalidades (CRUD)
Create: El usuario puede crear su propia biblioteca única.

Read: Los datos se almacenan en una cuenta vinculada al usuario (PDA).

Update: Se pueden agregar libros a la lista y cambiar su disponibilidad (prestado/disponible).

Delete: El usuario puede cerrar la cuenta y recuperar los SOL de la renta.

Requisitos Técnicos
Uso de PDAs para seguridad y organización de datos.

Framework Anchor 0.30.1.

Desplegado en Devnet.
