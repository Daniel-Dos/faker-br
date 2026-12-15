//! Utilidades internas de normalização de texto e de datas.
//!
//! A aritmética de datas usa o algoritmo *civil-from-days* de Howard Hinnant,
//! que trabalha com dias desde 1970-01-01 e não depende de nenhuma crate extra.

use std::time::{SystemTime, UNIX_EPOCH};

/// Converte o texto para minúsculas e remove os diacríticos do português.
///
/// Usada para transformar nomes acentuados (`"Antônio"`) em algo seguro para
/// *handles* e endereços de e-mail (`"antonio"`). O `to_lowercase` roda antes do
/// `match` para que letras acentuadas maiúsculas (`Ç`, `Á`, `Ê`) sejam tratadas
/// pelo mesmo braço das minúsculas.
pub(crate) fn normalizar(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            outro => outro,
        })
        .collect()
}

/// Data de hoje no fuso **UTC**, como `(ano, mês, dia)`.
///
/// O relógio do sistema é lido via [`SystemTime`]; como não há dependência de
/// fuso horário, quem estiver em UTC-3 pode ver o dia seguinte por algumas horas
/// depois da meia-noite local. Para gerar dados fictícios isso é irrelevante.
pub(crate) fn hoje() -> (i32, u32, u32) {
    let dias = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(decorrido) => (decorrido.as_secs() / 86_400) as i64,
        Err(antes) => -((antes.duration().as_secs() / 86_400) as i64),
    };

    data_desde_dias(dias)
}

/// Quantidade de dias de um mês, considerando anos bissextos.
pub(crate) fn dias_no_mes(ano: i32, mes: u32) -> u32 {
    match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if bissexto(ano) => 29,
        2 => 28,
        _ => 0,
    }
}

fn bissexto(ano: i32) -> bool {
    (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0
}

/// Converte uma data em dias desde 1970-01-01.
///
/// Algoritmo *days-from-civil* de Howard Hinnant.
pub(crate) fn dias_desde_epoca(ano: i32, mes: u32, dia: u32) -> i64 {
    let ano = i64::from(if mes <= 2 { ano - 1 } else { ano });
    let era = if ano >= 0 { ano } else { ano - 399 } / 400;
    let ano_na_era = (ano - era * 400) as u64; // [0, 399]
    let mes_deslocado = u64::from(if mes > 2 { mes - 3 } else { mes + 9 }); // [0, 11]
    let dia_do_ano = (153 * mes_deslocado + 2) / 5 + u64::from(dia) - 1; // [0, 365]
    let dia_da_era = ano_na_era * 365 + ano_na_era / 4 - ano_na_era / 100 + dia_do_ano;

    era * 146_097 + dia_da_era as i64 - 719_468
}

/// Converte dias desde 1970-01-01 em `(ano, mês, dia)`.
///
/// Algoritmo *civil-from-days* de Howard Hinnant, o inverso de
/// [`dias_desde_epoca`].
pub(crate) fn data_desde_dias(dias: i64) -> (i32, u32, u32) {
    let deslocado = dias + 719_468;
    let era = if deslocado >= 0 {
        deslocado
    } else {
        deslocado - 146_096
    } / 146_097;
    let dia_da_era = (deslocado - era * 146_097) as u64; // [0, 146096]
    let ano_na_era =
        (dia_da_era - dia_da_era / 1460 + dia_da_era / 36_524 - dia_da_era / 146_096) / 365;
    let ano = ano_na_era as i64 + era * 400;
    let dia_do_ano = dia_da_era - (365 * ano_na_era + ano_na_era / 4 - ano_na_era / 100); // [0, 365]
    let mes_deslocado = (5 * dia_do_ano + 2) / 153; // [0, 11]
    let dia = (dia_do_ano - (153 * mes_deslocado + 2) / 5 + 1) as u32;
    let mes = if mes_deslocado < 10 {
        mes_deslocado + 3
    } else {
        mes_deslocado - 9
    } as u32;

    let ano = if mes <= 2 { ano + 1 } else { ano };
    (ano as i32, mes, dia)
}

#[cfg(test)]
mod tests {
    use super::{data_desde_dias, dias_desde_epoca, dias_no_mes, normalizar};

    #[test]
    fn normalizar_should_lowercase_and_strip_accents() {
        assert_eq!(normalizar("Antônio Gonçalves"), "antonio goncalves");
    }

    #[test]
    fn normalizar_should_handle_every_accent_used_in_dados() {
        assert_eq!(normalizar("Jéssica Íris"), "jessica iris");
        assert_eq!(normalizar("Sá Ávila"), "sa avila");
        assert_eq!(normalizar("Luís Araújo"), "luis araujo");
        assert_eq!(normalizar("Sônia Assunção"), "sonia assuncao");
    }

    #[test]
    fn normalizar_should_keep_ascii_text_untouched() {
        assert_eq!(normalizar("silva"), "silva");
        assert_eq!(normalizar("SILVA"), "silva");
    }

    #[test]
    fn dias_desde_epoca_should_match_known_dates() {
        assert_eq!(dias_desde_epoca(1970, 1, 1), 0);
        assert_eq!(dias_desde_epoca(2000, 1, 1), 10_957);
        assert_eq!(dias_desde_epoca(2024, 2, 29), 19_782);
    }

    #[test]
    fn data_desde_dias_should_be_the_inverse_of_dias_desde_epoca() {
        for dias in [0, 1, 59, 60, 61, 10_957, 19_782, 20_000, 25_000] {
            let (ano, mes, dia) = data_desde_dias(dias);
            assert_eq!(
                dias_desde_epoca(ano, mes, dia),
                dias,
                "ida e volta falhou para {dias} -> {ano}-{mes}-{dia}"
            );
        }
    }

    #[test]
    fn dias_no_mes_should_respect_leap_years() {
        assert_eq!(dias_no_mes(2024, 2), 29);
        assert_eq!(dias_no_mes(2023, 2), 28);
        assert_eq!(dias_no_mes(1900, 2), 28);
        assert_eq!(dias_no_mes(2000, 2), 29);
        assert_eq!(dias_no_mes(2026, 4), 30);
        assert_eq!(dias_no_mes(2026, 12), 31);
    }
}
