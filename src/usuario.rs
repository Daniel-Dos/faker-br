//! Geração de nomes de usuário (*handles*) a partir de nomes brasileiros.
//!
//! O formato padrão é `"nome.sobrenome"`, tudo em minúsculas e sem acentos,
//! pronto para ser usado como login ou parte de um endereço de e-mail.

use rand::RngExt;

use crate::pessoa;
use crate::util::normalizar;

/// Sorteia um nome de usuário no formato `"nome.sobrenome"`.
///
/// O nome e o sobrenome saem das mesmas listas usadas por [`crate::pessoa`] e
/// são normalizados: minúsculos, sem acentos e separados por um ponto.
///
/// # Exemplo
///
/// ```
/// let usuario = faker_br::usuario::nome_usuario();
/// assert_eq!(usuario.matches('.').count(), 1);
/// assert!(usuario.chars().all(|c| c.is_ascii_lowercase() || c == '.'));
/// ```
pub fn nome_usuario() -> String {
    nome_usuario_com(&mut rand::rng())
}

pub(crate) fn nome_usuario_com<R: RngExt>(rng: &mut R) -> String {
    nome_usuario_a_partir_de(pessoa::primeiro_nome_com(rng), pessoa::sobrenome_com(rng))
}

/// Monta o nome de usuário a partir de um nome e um sobrenome já sorteados.
///
/// Usada por [`crate::ficticio::Pessoa`] para que o *handle* fale da mesma
/// pessoa que os demais campos.
pub(crate) fn nome_usuario_a_partir_de(nome: &str, sobrenome: &str) -> String {
    format!("{}.{}", normalizar(nome), normalizar(sobrenome))
}
