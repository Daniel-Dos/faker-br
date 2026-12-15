//! Geração de dados fictícios brasileiros para testes e *seeding*.
//!
//! Biblioteca minimalista para produzir dados de teste e *seeding* de bancos de
//! dados que seguem os padrões brasileiros. A única dependência é [`rand`], e as
//! listas de dados são *slices* estáticos, então cada sorteio evita alocações
//! desnecessárias.
//!
//! O módulo [`pessoa`] oferece nomes, o módulo [`nascimento`] datas de
//! nascimento e idades, o módulo [`usuario`] monta nomes de usuário, o módulo
//! [`email`] endereços de e-mail a partir deles, o módulo [`documentos`] gera
//! CPF e CNPJ com os dígitos verificadores calculados na geração, o módulo
//! [`contato`] telefones e DDDs e o módulo [`endereco`] UFs, cidades, CEPs e
//! logradouros. O módulo [`ficticio`] reúne tudo em registros coerentes.
//!
//! Esta crate apenas gera dados: ela não valida documentos de entrada — essa
//! verificação cabe ao sistema consumidor.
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
mod util;

/// Compila os blocos de código do README como doctests.
///
/// Só existe durante `cargo test --doc`, então não entra na API pública.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;

pub mod contato;
pub mod documentos;
pub mod email;
pub mod endereco;
pub mod ficticio;
pub mod nascimento;
pub mod pessoa;
pub mod usuario;
