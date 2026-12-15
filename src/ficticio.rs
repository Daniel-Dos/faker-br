//! Registros completos e coerentes de dados fictícios.
//!
//! As funções soltas de cada módulo (`pessoa`, `usuario`, `email`, `endereco`)
//! sorteiam de forma independente, então combiná-las produz um registro
//! incoerente. Use [`Pessoa`] e [`Empresa`] quando todos os dados precisam
//! falar da mesma pessoa ou empresa fictícia.

use std::fmt;

use rand::RngExt;
use rand::seq::IndexedRandom;

use crate::{contato, dados, documentos, email, endereco, nascimento, pessoa, usuario};

/// Uma pessoa fictícia com todos os dados derivados do mesmo par
/// nome/sobrenome.
///
/// Os campos são públicos para leitura, mas a struct é `#[non_exhaustive]`:
/// construa-a com [`Pessoa::gerar`] ou [`Pessoa::gerar_com`]. Isso permite que
/// novos campos sejam adicionados sem quebrar a API.
///
/// # Exemplo
///
/// ```
/// let p = faker_br::ficticio::Pessoa::gerar();
/// assert_eq!(p.nome_completo, format!("{} {}", p.primeiro_nome, p.sobrenome));
/// assert_eq!(p.email, format!("{}@example.com", p.usuario));
/// assert_eq!(p.uf.len(), 2);
/// ```
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Pessoa {
    /// Primeiro nome sorteado, com a acentuação original.
    pub primeiro_nome: &'static str,
    /// Sobrenome sorteado, com a acentuação original.
    pub sobrenome: &'static str,
    /// `"Primeiro Sobrenome"`, pronto para exibição.
    pub nome_completo: String,
    /// *Handle* no formato `"nome.sobrenome"`, minúsculo e sem acentos.
    pub usuario: String,
    /// E-mail com a mesma parte local de [`Pessoa::usuario`].
    pub email: String,
    /// Sigla do estado sorteado, como `"SP"`.
    pub uf: &'static str,
    /// Nome do **mesmo** estado de [`Pessoa::uf`], como `"São Paulo"`.
    pub estado: &'static str,
    /// Cidade do **mesmo** estado de [`Pessoa::uf`], como `"Campinas"`.
    pub cidade: &'static str,
    /// CEP da faixa do estado de [`Pessoa::uf`], como `"01310-100"`.
    pub cep: String,
    /// Logradouro, como `"Rua das Acácias"`.
    pub logradouro: String,
    /// DDD do **mesmo** estado de [`Pessoa::uf`].
    pub ddd: u8,
    /// Celular formatado como `"(11) 98765-4321"`.
    pub telefone: String,
    /// Data de nascimento no formato `"dd/mm/aaaa"`.
    pub data_nascimento: String,
    /// Idade em anos completos, coerente com [`Pessoa::data_nascimento`].
    pub idade: u8,
    /// CPF formatado como `"123.456.789-00"`.
    pub cpf: String,
}

impl Pessoa {
    /// Gera uma pessoa fictícia usando o gerador global de thread.
    ///
    /// # Exemplo
    ///
    /// ```
    /// let p = faker_br::ficticio::Pessoa::gerar();
    /// assert!(!p.primeiro_nome.is_empty());
    /// assert!(!p.email.is_empty());
    /// ```
    pub fn gerar() -> Self {
        Self::gerar_com(&mut rand::rng())
    }

    /// Gera uma pessoa fictícia usando o gerador informado.
    ///
    /// Use esta função para reproduzir a mesma sequência em testes com um
    /// gerador semeado.
    pub fn gerar_com<R: RngExt>(rng: &mut R) -> Self {
        let primeiro_nome = pessoa::primeiro_nome_com(rng);
        let sobrenome = pessoa::sobrenome_com(rng);
        let usuario = usuario::nome_usuario_a_partir_de(primeiro_nome, sobrenome);
        let (uf, estado, cidade) = endereco::localidade_com(rng);
        let ddd = contato::ddd_com_uf(rng, uf);
        let nasc = nascimento::nascimento_com(rng);

        Self {
            primeiro_nome,
            sobrenome,
            nome_completo: format!("{primeiro_nome} {sobrenome}"),
            email: email::email_para(&usuario),
            usuario,
            uf,
            estado,
            cidade,
            cep: endereco::cep_com_uf(rng, uf, true),
            logradouro: endereco::logradouro_com(rng),
            ddd,
            telefone: contato::celular_com_ddd(rng, ddd, true),
            data_nascimento: nasc.to_string(),
            idade: nasc.idade,
            cpf: documentos::cpf_com(rng, true),
        }
    }
}

impl fmt::Display for Pessoa {
    /// Formata como `"Nome Completo <email>"`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} <{}>", self.nome_completo, self.email)
    }
}

/// Uma empresa fictícia com razão social, CNPJ e localização coerentes.
///
/// Como [`Pessoa`], é `#[non_exhaustive]`: construa com [`Empresa::gerar`] ou
/// [`Empresa::gerar_com`].
///
/// # Exemplo
///
/// ```
/// let e = faker_br::ficticio::Empresa::gerar();
/// assert!(e.razao_social.ends_with(" LTDA"));
/// assert_eq!(e.cnpj.len(), 18); // "12.345.678/0001-99"
/// assert_eq!(e.uf.len(), 2);
/// ```
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Empresa {
    /// Razão social no formato `"Sobrenome Segmento LTDA"`.
    pub razao_social: String,
    /// CNPJ numérico formatado como `"12.345.678/0001-99"`.
    pub cnpj: String,
    /// Sigla do estado sorteado, como `"SP"`.
    pub uf: &'static str,
    /// Nome do **mesmo** estado de [`Empresa::uf`], como `"São Paulo"`.
    pub estado: &'static str,
    /// Cidade do **mesmo** estado de [`Empresa::uf`].
    pub cidade: &'static str,
    /// CEP da faixa do estado de [`Empresa::uf`], como `"01310-100"`.
    pub cep: String,
    /// Logradouro, como `"Avenida das Palmeiras"`.
    pub logradouro: String,
    /// DDD do **mesmo** estado de [`Empresa::uf`].
    pub ddd: u8,
    /// Telefone fixo formatado como `"(11) 3456-7890"`.
    pub telefone: String,
}

impl Empresa {
    /// Gera uma empresa fictícia usando o gerador global de thread.
    ///
    /// # Exemplo
    ///
    /// ```
    /// let e = faker_br::ficticio::Empresa::gerar();
    /// assert!(!e.razao_social.is_empty());
    /// assert!(!e.cnpj.is_empty());
    /// assert!(!e.cidade.is_empty());
    /// ```
    pub fn gerar() -> Self {
        Self::gerar_com(&mut rand::rng())
    }

    /// Gera uma empresa fictícia usando o gerador informado.
    pub fn gerar_com<R: RngExt>(rng: &mut R) -> Self {
        let sobrenome = pessoa::sobrenome_com(rng);
        let segmento = dados::SEGMENTOS
            .choose(rng)
            .copied()
            .expect("SEGMENTOS nunca é vazio");
        let (uf, estado, cidade) = endereco::localidade_com(rng);
        let ddd = contato::ddd_com_uf(rng, uf);

        Self {
            razao_social: format!("{sobrenome} {segmento} LTDA"),
            cnpj: documentos::cnpj_com(rng, true),
            uf,
            estado,
            cidade,
            cep: endereco::cep_com_uf(rng, uf, true),
            logradouro: endereco::logradouro_com(rng),
            ddd,
            telefone: contato::telefone_fixo_com_ddd(rng, ddd, true),
        }
    }
}

impl fmt::Display for Empresa {
    /// Formata como `"Razão Social <cnpj>"`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} <{}>", self.razao_social, self.cnpj)
    }
}
