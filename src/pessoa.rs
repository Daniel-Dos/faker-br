//! Geração de nomes de pessoas.
//!
//! As funções públicas usam o gerador global de thread do [`rand`], então não é
//! necessário passar nenhum *seed* nem estado. Para reproduzir uma sequência em
//! testes, use as variantes internas que recebem um `Rng` explícito.

use rand::RngExt;
use rand::seq::IndexedRandom;

use crate::dados;

/// Sorteia um primeiro nome brasileiro.
///
/// O valor retornado é um *slice* estático, portanto não há alocação.
///
/// # Exemplo
///
/// ```
/// let nome = faker_br::pessoa::primeiro_nome();
/// assert!(!nome.is_empty());
/// assert!(!nome.contains(' '));
/// ```
pub fn primeiro_nome() -> &'static str {
    primeiro_nome_com(&mut rand::rng())
}

pub(crate) fn primeiro_nome_com<R: RngExt>(rng: &mut R) -> &'static str {
    dados::NOMES
        .choose(rng)
        .copied()
        .expect("NOMES nunca é vazio")
}

/// Sorteia um sobrenome brasileiro.
///
/// O valor retornado é um *slice* estático, portanto não há alocação.
///
/// # Exemplo
///
/// ```
/// let sobrenome = faker_br::pessoa::sobrenome();
/// assert!(!sobrenome.is_empty());
/// assert!(!sobrenome.contains(' '));
/// ```
pub fn sobrenome() -> &'static str {
    sobrenome_com(&mut rand::rng())
}

pub(crate) fn sobrenome_com<R: RngExt>(rng: &mut R) -> &'static str {
    dados::SOBRENOMES
        .choose(rng)
        .copied()
        .expect("SOBRENOMES nunca é vazio")
}

/// Sorteia um nome completo no formato `"Primeiro Sobrenome"`.
///
/// A string é montada com uma única alocação.
///
/// # Exemplo
///
/// ```
/// let nome = faker_br::pessoa::nome_completo();
/// assert_eq!(nome.matches(' ').count(), 1);
/// assert!(!nome.starts_with(' '));
/// assert!(!nome.ends_with(' '));
/// ```
pub fn nome_completo() -> String {
    nome_completo_com(&mut rand::rng())
}

fn nome_completo_com<R: RngExt>(rng: &mut R) -> String {
    format!("{} {}", primeiro_nome_com(rng), sobrenome_com(rng))
}
