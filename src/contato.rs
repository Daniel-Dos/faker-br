//! Geração de telefones brasileiros.
//!
//! Todo DDD sorteado é de uma faixa ativa no Brasil. O número local segue o
//! formato atual: celular com nove dígitos começando por `9` e telefone fixo
//! com oito dígitos começando por `2` a `5`.
//!
//! As funções públicas usam o gerador global de thread do [`rand`].

use rand::RngExt;
use rand::seq::IndexedRandom;

use crate::dados;

/// Sorteia um DDD válido em uso no Brasil.
///
/// # Exemplo
///
/// ```
/// let ddd = faker_br::contato::ddd();
/// assert!((11..=99).contains(&ddd));
/// ```
pub fn ddd() -> u8 {
    ddd_com(&mut rand::rng())
}

/// Sorteia um celular com DDD, no padrão de nove dígitos.
///
/// Com `formatado = true` o retorno tem o formato `"(11) 98765-4321"`; com
/// `false`, apenas os onze dígitos, DDD incluído.
///
/// # Exemplo
///
/// ```
/// let celular = faker_br::contato::celular(false);
/// assert_eq!(celular.len(), 11);
/// assert!(celular[2..].starts_with('9'));
/// assert!(celular.chars().all(|c| c.is_ascii_digit()));
/// ```
pub fn celular(formatado: bool) -> String {
    celular_com(&mut rand::rng(), formatado)
}

/// Sorteia um telefone fixo com DDD, no padrão de oito dígitos.
///
/// Com `formatado = true` o retorno tem o formato `"(11) 3456-7890"`; com
/// `false`, apenas os dez dígitos, DDD incluído.
///
/// # Exemplo
///
/// ```
/// let fixo = faker_br::contato::telefone_fixo(true);
/// assert_eq!(fixo.len(), 14);
/// assert!(fixo.starts_with('('));
/// assert_eq!(fixo.matches('-').count(), 1);
/// ```
pub fn telefone_fixo(formatado: bool) -> String {
    telefone_fixo_com(&mut rand::rng(), formatado)
}

pub(crate) fn ddd_com<R: RngExt>(rng: &mut R) -> u8 {
    let total: usize = dados::DDDS_POR_UF.iter().map(|(_, ddds)| ddds.len()).sum();
    let mut alvo = rng.random_range(0..total);

    for (_, ddds) in dados::DDDS_POR_UF {
        if alvo < ddds.len() {
            return ddds[alvo];
        }

        alvo -= ddds.len();
    }

    unreachable!("o índice sorteado sempre cai dentro de um DDD")
}

/// Sorteia um DDD da UF informada.
///
/// Usada por [`crate::ficticio::Pessoa`] para que o telefone use um DDD do
/// mesmo estado.
pub(crate) fn ddd_com_uf<R: RngExt>(rng: &mut R, uf: &str) -> u8 {
    dados::DDDS_POR_UF
        .iter()
        .find(|(sigla, _)| *sigla == uf)
        .and_then(|(_, ddds)| ddds.choose(rng))
        .copied()
        .unwrap_or_else(|| ddd_com(rng))
}

pub(crate) fn celular_com<R: RngExt>(rng: &mut R, formatado: bool) -> String {
    let ddd = ddd_com(rng);

    celular_com_ddd(rng, ddd, formatado)
}

pub(crate) fn celular_com_ddd<R: RngExt>(rng: &mut R, ddd: u8, formatado: bool) -> String {
    let primeiro = rng.random_range(90000..100_000u32);
    let segundo = rng.random_range(0..10_000u32);

    if formatado {
        format!("({ddd:02}) {primeiro}-{segundo:04}")
    } else {
        format!("{ddd:02}{primeiro}{segundo:04}")
    }
}

pub(crate) fn telefone_fixo_com<R: RngExt>(rng: &mut R, formatado: bool) -> String {
    let ddd = ddd_com(rng);

    telefone_fixo_com_ddd(rng, ddd, formatado)
}

pub(crate) fn telefone_fixo_com_ddd<R: RngExt>(rng: &mut R, ddd: u8, formatado: bool) -> String {
    let primeiro = rng.random_range(2_000..6_000u32);
    let segundo = rng.random_range(0..10_000u32);

    if formatado {
        format!("({ddd:02}) {primeiro}-{segundo:04}")
    } else {
        format!("{ddd:02}{primeiro}{segundo:04}")
    }
}

#[cfg(test)]
mod tests {
    use super::{celular_com_ddd, ddd_com_uf, telefone_fixo_com_ddd};

    #[test]
    fn ddd_com_uf_should_only_return_ddds_of_the_state() {
        let mut rng = rand::rng();

        for _ in 0..1_000 {
            let ddd = ddd_com_uf(&mut rng, "SP");
            assert!((11..=19).contains(&ddd), "DDD fora de SP: {ddd}");
        }
    }

    #[test]
    fn phone_helpers_should_embed_the_given_ddd() {
        let mut rng = rand::rng();

        for _ in 0..1_000 {
            let celular = celular_com_ddd(&mut rng, 11, true);
            assert!(celular.starts_with("(11) "));
            assert_eq!(celular.len(), 15);

            let fixo = telefone_fixo_com_ddd(&mut rng, 47, false);
            assert!(fixo.starts_with("47"));
            assert_eq!(fixo.len(), 10);
        }
    }
}
