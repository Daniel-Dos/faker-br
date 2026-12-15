//! Geração de datas de nascimento e idades.
//!
//! A data é sorteada dentro de uma janela de dias relativa a hoje (UTC) e a
//! idade é **calculada** a partir dela, então as duas nunca divergem. Toda a
//! aritmética de calendário é interna, sem dependência de `chrono`.

use rand::RngExt;

use crate::util;

/// Idade mínima usada por [`nascimento`] e por [`crate::ficticio::Pessoa`].
pub const IDADE_MINIMA_PADRAO: u8 = 18;

/// Idade máxima usada por [`nascimento`] e por [`crate::ficticio::Pessoa`].
pub const IDADE_MAXIMA_PADRAO: u8 = 80;

/// Idade máxima aceita, para manter a data dentro de um intervalo plausível.
const IDADE_LIMITE: u8 = 120;

/// Data de nascimento fictícia, sempre válida no calendário gregoriano.
///
/// A `idade` é derivada da própria data em relação a hoje (UTC), então nunca
/// fica incoerente com `dia`/`mes`/`ano`.
///
/// # Exemplo
///
/// ```
/// let nascimento = faker_br::nascimento::nascimento();
/// assert!(nascimento.idade >= 18 && nascimento.idade <= 80);
/// assert!((1..=12).contains(&nascimento.mes));
/// println!("{}", nascimento); // "14/03/1987"
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nascimento {
    /// Dia do mês, de 1 a 31.
    pub dia: u8,
    /// Mês, de 1 a 12.
    pub mes: u8,
    /// Ano com quatro dígitos.
    pub ano: u16,
    /// Idade em anos completos na data de geração.
    pub idade: u8,
}

impl std::fmt::Display for Nascimento {
    /// Formata como `"dd/mm/aaaa"`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}/{:02}/{}", self.dia, self.mes, self.ano)
    }
}

/// Sorteia uma data de nascimento com idade entre
/// [`IDADE_MINIMA_PADRAO`] e [`IDADE_MAXIMA_PADRAO`].
///
/// # Exemplo
///
/// ```
/// let nascimento = faker_br::nascimento::nascimento();
/// let texto = nascimento.to_string();
/// let partes: Vec<_> = texto.split('/').collect();
/// assert_eq!(partes.len(), 3);
/// assert_eq!(partes[2].len(), 4);
/// ```
pub fn nascimento() -> Nascimento {
    nascimento_com(&mut rand::rng())
}

/// Sorteia uma data de nascimento com a idade na faixa informada.
///
/// Os valores são inclusivos. Se `idade_min` for maior que `idade_max`, os dois
/// são trocados; idades acima de 120 são limitadas a 120.
///
/// # Exemplo
///
/// ```
/// let crianca = faker_br::nascimento::nascimento_entre(0, 12);
/// assert!(crianca.idade <= 12);
/// ```
pub fn nascimento_entre(idade_min: u8, idade_max: u8) -> Nascimento {
    nascimento_entre_com(&mut rand::rng(), idade_min, idade_max)
}

pub(crate) fn nascimento_com<R: RngExt>(rng: &mut R) -> Nascimento {
    nascimento_entre_com(rng, IDADE_MINIMA_PADRAO, IDADE_MAXIMA_PADRAO)
}

pub(crate) fn nascimento_entre_com<R: RngExt>(
    rng: &mut R,
    idade_min: u8,
    idade_max: u8,
) -> Nascimento {
    sortear_nascimento(rng, util::hoje(), idade_min, idade_max)
}

fn sortear_nascimento<R: RngExt>(
    rng: &mut R,
    hoje: (i32, u32, u32),
    idade_min: u8,
    idade_max: u8,
) -> Nascimento {
    let (idade_min, idade_max) = if idade_min <= idade_max {
        (idade_min, idade_max)
    } else {
        (idade_max, idade_min)
    };
    let idade_min = u32::from(idade_min.min(IDADE_LIMITE));
    let idade_max = u32::from(idade_max.min(IDADE_LIMITE));

    // Quem nasceu exatamente `idade_min` anos atrás tem `idade_min` hoje; quem
    // nasceu um dia depois do limite de `idade_max + 1` anos tem `idade_max`.
    let (ano, mes, dia) = data_menos_anos(hoje, idade_max + 1);
    let inicio = util::dias_desde_epoca(ano, mes, dia) + 1;

    let (ano, mes, dia) = data_menos_anos(hoje, idade_min);
    let fim = util::dias_desde_epoca(ano, mes, dia);

    let dias = rng.random_range(inicio..=fim);
    let (ano, mes, dia) = util::data_desde_dias(dias);

    Nascimento {
        dia: dia as u8,
        mes: mes as u8,
        ano: ano as u16,
        idade: idade_em(hoje, (ano, mes, dia)) as u8,
    }
}

/// Subtrai anos de uma data, movendo 29/02 para 01/03 quando o ano não é
/// bissexto.
fn data_menos_anos((ano, mes, dia): (i32, u32, u32), anos: u32) -> (i32, u32, u32) {
    let ano = ano - anos as i32;

    if dia <= util::dias_no_mes(ano, mes) {
        (ano, mes, dia)
    } else {
        (ano, mes + 1, 1)
    }
}

/// Anos completos entre o nascimento e hoje.
fn idade_em(
    (ano_hoje, mes_hoje, dia_hoje): (i32, u32, u32),
    (ano, mes, dia): (i32, u32, u32),
) -> u32 {
    let mut idade = (ano_hoje - ano) as u32;

    if (mes_hoje, dia_hoje) < (mes, dia) {
        idade -= 1;
    }

    idade
}

#[cfg(test)]
mod tests {
    use super::{data_menos_anos, idade_em, sortear_nascimento};

    const HOJE: (i32, u32, u32) = (2026, 6, 15);

    #[test]
    fn idade_em_should_count_complete_years() {
        assert_eq!(
            idade_em((2026, 6, 15), (2000, 6, 15)),
            26,
            "aniversário hoje"
        );
        assert_eq!(
            idade_em((2026, 6, 15), (2000, 6, 16)),
            25,
            "aniversário amanhã"
        );
        assert_eq!(
            idade_em((2026, 6, 15), (2000, 6, 14)),
            26,
            "aniversário ontem"
        );
        assert_eq!(idade_em((2026, 1, 1), (2025, 12, 31)), 0);
        assert_eq!(
            idade_em((2026, 2, 28), (2024, 2, 29)),
            1,
            "nascido em 29/02"
        );
    }

    #[test]
    fn data_menos_anos_should_move_february_29_in_non_leap_years() {
        assert_eq!(data_menos_anos((2026, 2, 28), 1), (2025, 2, 28));
        assert_eq!(data_menos_anos((2024, 2, 29), 1), (2023, 3, 1));
        assert_eq!(data_menos_anos((2024, 3, 1), 2), (2022, 3, 1));
    }

    #[test]
    fn sortear_nascimento_should_respect_the_requested_age_window() {
        let mut rng = rand::rng();

        for _ in 0..1_000 {
            let nascimento = sortear_nascimento(&mut rng, HOJE, 18, 18);
            assert_eq!(nascimento.idade, 18);
            assert!(
                (nascimento.ano, nascimento.mes, nascimento.dia) >= (2007, 6, 16)
                    && (nascimento.ano, nascimento.mes, nascimento.dia) <= (2008, 6, 15),
                "data fora da janela de 18 anos: {nascimento}"
            );
        }
    }

    #[test]
    fn sortear_nascimento_should_swap_inverted_bounds() {
        let mut rng = rand::rng();

        for _ in 0..1_000 {
            let idade = sortear_nascimento(&mut rng, HOJE, 40, 30).idade;
            assert!((30..=40).contains(&idade), "idade fora da faixa: {idade}");
        }
    }
}
