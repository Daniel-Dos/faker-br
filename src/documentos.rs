//! Geração de documentos brasileiros com dígitos verificadores calculados.
//!
//! Três geradores: CPF (sempre numérico), CNPJ numérico e CNPJ alfanumérico —
//! formato da Receita Federal que convive com o numérico. Os dígitos
//! verificadores são calculados na geração e sequências repetidas
//! (`111.111.111-11`) são descartadas.
//!
//! Não há funções de validação aqui: a checagem de documentos de entrada é
//! responsabilidade do sistema consumidor.
//!
//! # Exemplo
//!
//! ```
//! let cpf = faker_br::documentos::cpf(true);
//! assert_eq!(cpf.len(), 14); // "123.456.789-00"
//!
//! let cnpj = faker_br::documentos::cnpj(false);
//! assert_eq!(cnpj.len(), 14); // "12345678000199"
//!
//! let alfanumerico = faker_br::documentos::cnpj_alfanumerico(true);
//! assert_eq!(alfanumerico.len(), 18); // "12.ABC.345/01DE-35"
//! ```

use rand::RngExt;

/// Pesos do primeiro dígito verificador do CPF.
const PESOS_CPF_DV1: [usize; 9] = [10, 9, 8, 7, 6, 5, 4, 3, 2];

/// Pesos do segundo dígito verificador do CPF.
const PESOS_CPF_DV2: [usize; 10] = [11, 10, 9, 8, 7, 6, 5, 4, 3, 2];

/// Pesos do primeiro dígito verificador do CNPJ.
const PESOS_CNPJ_DV1: [usize; 12] = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];

/// Pesos do segundo dígito verificador do CNPJ.
const PESOS_CNPJ_DV2: [usize; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];

/// Filial usada em todos os CNPJs gerados.
const FILIAL_PADRAO: [u8; 4] = *b"0001";

/// Caracteres permitidos no CNPJ alfanumérico, em ordem crescente de valor.
const ALFABETO_CNPJ: &[u8; 36] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// Sorteia um CPF com dígitos verificadores válidos.
///
/// Com `formatado = true` o retorno tem o formato `"123.456.789-00"`; com
/// `false`, apenas os 11 dígitos.
///
/// # Exemplo
///
/// ```
/// let cpf = faker_br::documentos::cpf(false);
/// assert_eq!(cpf.len(), 11);
/// assert!(cpf.chars().all(|c| c.is_ascii_digit()));
/// ```
pub fn cpf(formatado: bool) -> String {
    cpf_com(&mut rand::rng(), formatado)
}

/// Sorteia um CNPJ numérico com dígitos verificadores válidos.
///
/// Com `formatado = true` o retorno tem o formato `"12.345.678/0001-99"`; com
/// `false`, apenas os 14 dígitos.
///
/// # Exemplo
///
/// ```
/// let cnpj = faker_br::documentos::cnpj(false);
/// assert_eq!(cnpj.len(), 14);
/// assert!(cnpj.chars().all(|c| c.is_ascii_digit()));
/// ```
pub fn cnpj(formatado: bool) -> String {
    cnpj_com(&mut rand::rng(), formatado)
}

/// Sorteia um CNPJ alfanumérico com dígitos verificadores válidos.
///
/// Os 12 primeiros caracteres podem ser dígitos ou letras maiúsculas; os dois
/// verificadores são sempre numéricos, como manda o padrão da Receita Federal.
/// Com `formatado = true` o retorno tem o formato `"12.ABC.345/01DE-35"`.
///
/// # Exemplo
///
/// ```
/// let cnpj = faker_br::documentos::cnpj_alfanumerico(true);
/// assert_eq!(cnpj.len(), 18);
/// let (corpo, verificadores) = cnpj.rsplit_once('-').expect("deve haver hífen");
/// assert!(verificadores.chars().all(|c| c.is_ascii_digit()));
/// assert!(corpo.contains('/'));
/// ```
pub fn cnpj_alfanumerico(formatado: bool) -> String {
    cnpj_alfanumerico_com(&mut rand::rng(), formatado)
}

pub(crate) fn cpf_com<R: RngExt>(rng: &mut R, formatado: bool) -> String {
    let mut digitos = [0u8; 11];

    loop {
        for digito in &mut digitos[..9] {
            *digito = rng.random_range(0..10u8);
        }

        if !todos_iguais(&digitos[..9]) {
            break;
        }
    }

    digitos[9] = calcular_dv(digitos[..9].iter().map(|d| usize::from(*d)), &PESOS_CPF_DV1);
    digitos[10] = calcular_dv(
        digitos[..10].iter().map(|d| usize::from(*d)),
        &PESOS_CPF_DV2,
    );

    let texto: String = digitos.iter().map(|d| char::from(b'0' + d)).collect();

    if formatado {
        format!(
            "{}.{}.{}-{}",
            &texto[0..3],
            &texto[3..6],
            &texto[6..9],
            &texto[9..11]
        )
    } else {
        texto
    }
}

pub(crate) fn cnpj_com<R: RngExt>(rng: &mut R, formatado: bool) -> String {
    let mut base = [b'0'; 12];

    for digito in &mut base[..8] {
        *digito = b'0' + rng.random_range(0..10u8);
    }
    base[8..12].copy_from_slice(&FILIAL_PADRAO);

    let dv1 = calcular_dv(base.iter().map(|d| valor_do_caractere(*d)), &PESOS_CNPJ_DV1);

    let mut corpo = [0u8; 13];
    corpo[..12].copy_from_slice(&base);
    corpo[12] = b'0' + dv1;

    let dv2 = calcular_dv(
        corpo.iter().map(|d| valor_do_caractere(*d)),
        &PESOS_CNPJ_DV2,
    );
    let texto = montar_texto(&corpo, b'0' + dv2);

    formatar_cnpj(&texto, formatado)
}

pub(crate) fn cnpj_alfanumerico_com<R: RngExt>(rng: &mut R, formatado: bool) -> String {
    let mut base = [b'0'; 12];

    loop {
        for caractere in &mut base {
            *caractere = ALFABETO_CNPJ[rng.random_range(0..ALFABETO_CNPJ.len())];
        }

        if !todos_iguais(&base) {
            break;
        }
    }

    let dv1 = calcular_dv(base.iter().map(|c| valor_do_caractere(*c)), &PESOS_CNPJ_DV1);

    let mut corpo = [0u8; 13];
    corpo[..12].copy_from_slice(&base);
    corpo[12] = b'0' + dv1;

    let dv2 = calcular_dv(
        corpo.iter().map(|c| valor_do_caractere(*c)),
        &PESOS_CNPJ_DV2,
    );
    let texto = montar_texto(&corpo, b'0' + dv2);

    formatar_cnpj(&texto, formatado)
}

/// Calcula o dígito verificador módulo 11 a partir dos valores e dos pesos.
fn calcular_dv(valores: impl Iterator<Item = usize>, pesos: &[usize]) -> u8 {
    let soma: usize = valores
        .zip(pesos.iter().copied())
        .map(|(valor, peso)| valor * peso)
        .sum();
    let resto = soma % 11;

    if resto < 2 { 0 } else { (11 - resto) as u8 }
}

/// Converte um caractere do CNPJ alfanumérico no valor usado pelo algoritmo:
/// o código ASCII menos 48 (`'0'` = 0, `'A'` = 17, `'Z'` = 42).
fn valor_do_caractere(caractere: u8) -> usize {
    usize::from(caractere - b'0')
}

fn todos_iguais(valores: &[u8]) -> bool {
    valores.windows(2).all(|par| par[0] == par[1])
}

fn montar_texto(corpo: &[u8; 13], verificador: u8) -> String {
    let mut texto = String::with_capacity(14);

    for caractere in corpo.iter().chain(std::iter::once(&verificador)) {
        texto.push(char::from(*caractere));
    }

    texto
}

fn formatar_cnpj(texto: &str, formatado: bool) -> String {
    if formatado {
        format!(
            "{}.{}.{}/{}-{}",
            &texto[0..2],
            &texto[2..5],
            &texto[5..8],
            &texto[8..12],
            &texto[12..14]
        )
    } else {
        texto.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::{PESOS_CNPJ_DV1, PESOS_CNPJ_DV2, PESOS_CPF_DV1, PESOS_CPF_DV2, calcular_dv};

    #[test]
    fn calcular_dv_should_reproduce_a_known_cpf() {
        // 111.444.777-35 é um CPF válido usado em exemplos oficiais.
        let base = [1, 1, 1, 4, 4, 4, 7, 7, 7];
        let dv1 = calcular_dv(base.into_iter(), &PESOS_CPF_DV1);
        assert_eq!(dv1, 3);

        let mut com_dv1 = base.to_vec();
        com_dv1.push(usize::from(dv1));
        let dv2 = calcular_dv(com_dv1.into_iter(), &PESOS_CPF_DV2);
        assert_eq!(dv2, 5);
    }

    #[test]
    fn calcular_dv_should_reproduce_a_known_numeric_cnpj() {
        // 11.222.333/0001-81 é um CNPJ válido usado em exemplos oficiais.
        let base = [1, 1, 2, 2, 2, 3, 3, 3, 0, 0, 0, 1];
        let dv1 = calcular_dv(base.into_iter(), &PESOS_CNPJ_DV1);
        assert_eq!(dv1, 8);

        let mut com_dv1 = base.to_vec();
        com_dv1.push(usize::from(dv1));
        let dv2 = calcular_dv(com_dv1.into_iter(), &PESOS_CNPJ_DV2);
        assert_eq!(dv2, 1);
    }

    #[test]
    fn calcular_dv_should_reproduce_the_official_alphanumeric_cnpj_example() {
        // 12.ABC.345/01DE-35, exemplo da Receita Federal para o novo formato.
        let base = [1, 2, 17, 18, 19, 3, 4, 5, 0, 1, 20, 21];
        let dv1 = calcular_dv(base.into_iter(), &PESOS_CNPJ_DV1);
        assert_eq!(dv1, 3);

        let mut com_dv1 = base.to_vec();
        com_dv1.push(usize::from(dv1));
        let dv2 = calcular_dv(com_dv1.into_iter(), &PESOS_CNPJ_DV2);
        assert_eq!(dv2, 5);
    }

    #[test]
    fn valor_do_caractere_should_follow_the_ascii_minus_48_rule() {
        assert_eq!(super::valor_do_caractere(b'0'), 0);
        assert_eq!(super::valor_do_caractere(b'9'), 9);
        assert_eq!(super::valor_do_caractere(b'A'), 17);
        assert_eq!(super::valor_do_caractere(b'Z'), 42);
    }
}
