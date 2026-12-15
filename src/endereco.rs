//! Geração de localidades e logradouros brasileiros.
//!
//! As funções públicas usam o gerador global de thread do [`rand`], então não é
//! necessário passar nenhum *seed* nem estado. UF, estado, cidade, CEP e
//! logradouro também podem ser obtidos de forma coerente por
//! [`crate::ficticio::Pessoa`].

use rand::RngExt;
use rand::seq::IndexedRandom;

use crate::dados;

/// Sorteia a sigla de um estado brasileiro, incluindo o Distrito Federal.
///
/// O valor retornado é um *slice* estático, portanto não há alocação.
///
/// # Exemplo
///
/// ```
/// let uf = faker_br::endereco::uf();
/// assert_eq!(uf.len(), 2);
/// assert!(uf.chars().all(|c| c.is_ascii_uppercase()));
/// ```
pub fn uf() -> &'static str {
    uf_e_estado_com(&mut rand::rng()).0
}

/// Sorteia o nome de um estado brasileiro, incluindo o Distrito Federal.
///
/// O valor retornado é um *slice* estático, portanto não há alocação.
///
/// # Exemplo
///
/// ```
/// let estado = faker_br::endereco::estado();
/// assert!(!estado.is_empty());
/// assert!(!estado.chars().any(char::is_control));
/// ```
pub fn estado() -> &'static str {
    uf_e_estado_com(&mut rand::rng()).1
}

/// Sorteia a sigla e o nome do **mesmo** estado.
///
/// Use esta função quando as duas informações precisam ser coerentes: chamar
/// [`uf`] e [`estado`] separadamente sorteia estados diferentes.
///
/// # Exemplo
///
/// ```
/// let (uf, estado) = faker_br::endereco::uf_e_estado();
/// assert_eq!(uf.len(), 2);
/// assert!(!estado.is_empty());
/// ```
pub fn uf_e_estado() -> (&'static str, &'static str) {
    uf_e_estado_com(&mut rand::rng())
}

/// Sorteia o nome de uma cidade brasileira.
///
/// O valor é um *slice* estático. Para garantir que a cidade pertença a um
/// estado específico, use [`cidade_e_uf`].
///
/// # Exemplo
///
/// ```
/// let cidade = faker_br::endereco::cidade();
/// assert!(!cidade.is_empty());
/// ```
pub fn cidade() -> &'static str {
    cidade_e_uf_com(&mut rand::rng()).0
}

/// Sorteia uma cidade e a UF do **mesmo** estado.
///
/// # Exemplo
///
/// ```
/// let (cidade, uf) = faker_br::endereco::cidade_e_uf();
/// assert!(!cidade.is_empty());
/// assert_eq!(uf.len(), 2);
/// ```
pub fn cidade_e_uf() -> (&'static str, &'static str) {
    cidade_e_uf_com(&mut rand::rng())
}

/// Sorteia um CEP de uma faixa real dos Correios.
///
/// Com `formatado = true` o retorno tem o formato `"01310-100"`; com `false`,
/// apenas os oito dígitos.
///
/// # Exemplo
///
/// ```
/// let cep = faker_br::endereco::cep(true);
/// assert_eq!(cep.len(), 9);
/// assert_eq!(cep.matches('-').count(), 1);
/// ```
pub fn cep(formatado: bool) -> String {
    cep_com(&mut rand::rng(), formatado)
}

/// Sorteia um logradouro, como `"Rua das Acácias"`.
///
/// # Exemplo
///
/// ```
/// let logradouro = faker_br::endereco::logradouro();
/// assert!(logradouro.contains(' '));
/// ```
pub fn logradouro() -> String {
    logradouro_com(&mut rand::rng())
}

/// Sorteia o par `(sigla, nome)` de um estado com o gerador informado.
///
/// Usada por [`crate::ficticio::Pessoa`] para que UF e estado sejam coerentes
/// sem sortear duas vezes.
pub(crate) fn uf_e_estado_com<R: RngExt>(rng: &mut R) -> (&'static str, &'static str) {
    dados::UF.choose(rng).copied().expect("UF nunca é vazio")
}

/// Sorteia uma cidade e a UF correspondente com o gerador informado.
fn cidade_e_uf_com<R: RngExt>(rng: &mut R) -> (&'static str, &'static str) {
    dados::CIDADES
        .choose(rng)
        .copied()
        .expect("CIDADES nunca é vazio")
}

/// Sorteia um CEP de uma faixa dos Correios com o gerador informado.
pub(crate) fn cep_com<R: RngExt>(rng: &mut R, formatado: bool) -> String {
    let (uf, _) = dados::CEPS_POR_UF
        .choose(rng)
        .copied()
        .expect("CEPS_POR_UF nunca é vazio");

    cep_com_uf(rng, uf, formatado)
}

/// Sorteia um CEP dentro das faixas da UF informada.
///
/// Usada por [`crate::ficticio::Pessoa`] para que o CEP pertença ao estado da
/// UF sorteada.
pub(crate) fn cep_com_uf<R: RngExt>(rng: &mut R, uf: &str, formatado: bool) -> String {
    let faixas = dados::CEPS_POR_UF
        .iter()
        .find(|(sigla, _)| *sigla == uf)
        .map(|(_, faixas)| *faixas)
        .unwrap_or_else(|| dados::CEPS_POR_UF[0].1);

    let (inicio, fim) = faixas
        .choose(rng)
        .copied()
        .expect("toda UF tem ao menos uma faixa de CEP");
    let prefixo = rng.random_range(inicio..=fim);
    let sufixo = rng.random_range(0..1_000u32);

    if formatado {
        format!("{prefixo:05}-{sufixo:03}")
    } else {
        format!("{prefixo:05}{sufixo:03}")
    }
}

/// Sorteia um logradouro com o gerador informado.
pub(crate) fn logradouro_com<R: RngExt>(rng: &mut R) -> String {
    let tipo = dados::TIPOS_LOGRADOURO
        .choose(rng)
        .copied()
        .expect("TIPOS_LOGRADOURO nunca é vazio");
    let nome = dados::NOMES_LOGRADOURO
        .choose(rng)
        .copied()
        .expect("NOMES_LOGRADOURO nunca é vazio");

    format!("{tipo} {nome}")
}

/// Localidade completa e coerente, usada por [`crate::ficticio::Pessoa`] e
/// [`crate::ficticio::Empresa`].
pub(crate) fn localidade_com<R: RngExt>(rng: &mut R) -> (&'static str, &'static str, &'static str) {
    let (cidade, uf) = cidade_e_uf_com(rng);
    let estado = dados::UF
        .iter()
        .find(|(sigla, _)| *sigla == uf)
        .map(|(_, estado)| *estado)
        .expect("toda cidade tem uma UF presente em UF");

    (uf, estado, cidade)
}

#[cfg(test)]
mod tests {
    use super::{cep_com_uf, localidade_com};
    use crate::dados;

    #[test]
    fn cep_com_uf_should_stay_within_the_state_range() {
        let mut rng = rand::rng();

        for _ in 0..1_000 {
            let cep = cep_com_uf(&mut rng, "SP", true);
            let prefixo: u32 = cep[..5].parse().expect("prefixo numérico");
            assert!((1_000..=19_999).contains(&prefixo), "CEP fora de SP: {cep}");
        }
    }

    #[test]
    fn localidade_com_should_match_city_state_and_uf() {
        let mut rng = rand::rng();

        for _ in 0..1_000 {
            let (uf, estado, cidade) = localidade_com(&mut rng);
            assert!(dados::CIDADES.contains(&(cidade, uf)));
            assert!(dados::UF.contains(&(uf, estado)));
        }
    }
}
