//! Geração de endereços de e-mail a partir de nomes brasileiros.
//!
//! O formato padrão é `"nome.sobrenome@example.com"`, tudo em minúsculas e sem
//! acentos, pronto para ser usado em cadastros e *seeding*.

use crate::usuario;
use rand::RngExt;

/// Domínio usado por [`nome_email`] quando nenhum outro é informado.
pub const DOMINIO_PADRAO: &str = "example.com";

/// Sorteia um e-mail no formato `"nome.sobrenome@example.com"`.
///
/// A parte local vem de [`crate::usuario::nome_usuario`], então as duas funções
/// sempre concordam: normalizadas, minúsculas e sem acentos.
///
/// # Exemplo
///
/// ```
/// let email = faker_br::email::nome_email();
/// let (local, dominio) = email.split_once('@').expect("deve haver um @");
/// assert_eq!(dominio, "example.com");
/// assert_eq!(local.matches('.').count(), 1);
/// assert!(email.chars().all(|c| c.is_ascii_lowercase() || c == '.' || c == '@'));
/// ```
pub fn nome_email() -> String {
    nome_email_com_dominio(DOMINIO_PADRAO)
}

/// Sorteia um e-mail usando o domínio informado.
///
/// O domínio é usado exatamente como recebido — sem normalização, validação nem
/// remoção de espaços. Um domínio vazio produz um endereço terminado em `"@"`.
///
/// # Exemplo
///
/// ```
/// let email = faker_br::email::nome_email_com_dominio("empresa.com.br");
/// assert!(email.ends_with("@empresa.com.br"));
/// assert!(!email.contains(' '));
/// ```
pub fn nome_email_com_dominio(dominio: &str) -> String {
    nome_email_com(&mut rand::rng(), dominio)
}

fn nome_email_com<R: RngExt>(rng: &mut R, dominio: &str) -> String {
    format!("{}@{dominio}", usuario::nome_usuario_com(rng))
}

/// Monta um e-mail a partir de uma parte local já calculada.
///
/// Usada por [`crate::ficticio::Pessoa`] para reaproveitar o *handle* sorteado
/// em vez de sortear outro nome.
pub(crate) fn email_para(local: &str) -> String {
    format!("{local}@{DOMINIO_PADRAO}")
}
