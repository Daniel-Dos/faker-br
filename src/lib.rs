//! Geração de dados fictícios brasileiros.
//!
//! Biblioteca minimalista para produzir dados de teste e *seeding* de bancos de
//! dados que seguem os padrões brasileiros. A única dependência é [`rand`], e as
//! listas de dados são *slices* estáticos, então cada sorteio evita alocações
//! desnecessárias.
//!
//! Nesta versão o módulo [`pessoa`] oferece a geração de nomes. E-mail,
//! documentos, contato e endereço estão no roadmap.
//!
//! # Exemplo
//!
//! ```
//! use faker_br::pessoa;
//!
//! let primeiro = pessoa::primeiro_nome();
//! assert!(!primeiro.is_empty());
//!
//! let completo = pessoa::nome_completo();
//! assert_eq!(completo.matches(' ').count(), 1);
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod dados;

pub mod pessoa;
