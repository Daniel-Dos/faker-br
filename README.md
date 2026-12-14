# faker-br

[![Crates.io](https://img.shields.io/crates/v/faker-br.svg)](https://crates.io/crates/faker-br)
[![docs.rs](https://docs.rs/faker-br/badge.svg)](https://docs.rs/faker-br)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#licença)

> Geração de dados fictícios brasileiros **válidos** — documentos, nomes, contatos e endereços — em Rust.

Biblioteca minimalista, rápida e idiomática para gerar dados de teste e *seeding* de bancos de dados
que respeitam os padrões brasileiros. Uma dependência só (`rand`), listas estáticas (`&'static [&'static str]`)
e dígitos verificadores calculados de verdade.

```rust
// Disponível hoje:
use faker_br::pessoa;

let primeiro = pessoa::primeiro_nome();       // "Maria"
let sobrenome = pessoa::sobrenome();          // "Silva"
let nome = pessoa::nome_completo();           // "Maria Silva"

// Planejado (ainda não implementado):
// documentos::cpf(true)        -> "123.456.789-00"
// documentos::cnpj(false)      -> "12345678000199"
// pessoa::email()              -> "maria.silva@example.com"
// contato::celular(true)       -> "(11) 98765-4321"
// endereco::cep(true)          -> "01310-100"
```

## Status do desenvolvimento

| Disponível na `v0.1.0` | Planejado |
|---|---|
| `pessoa::primeiro_nome()` | `pessoa::email()` |
| `pessoa::sobrenome()` | `documentos::cpf` / `documentos::cnpj` |
| `pessoa::nome_completo()` | `contato::ddd` / `celular` / `telefone_fixo` |
| | `endereco::uf` / `cidade` / `cep` / `logradouro` |

## Por que mais uma crate de *fake data*?

### Diferente do [`fake`](https://crates.io/crates/fake)

A [`fake`](https://crates.io/crates/fake) é excelente e já possui *locale* `pt_br` para nomes,
endereços e telefones. Mas ela **não gera documentos brasileiros válidos**. Nesta crate, todo CPF e
CNPJ emitido passa no algoritmo oficial de dígitos verificadores — e nunca cai nas sequências
inválidas conhecidas (ex.: `111.111.111-11`).

### Diferente das crates de validação

O ecossistema já tem boas opções para **validar** documentos:

| Crate | Foco |
|---|---|
| [`cpf`](https://crates.io/crates/cpf) | Parsing, validação e formatação de CPF |
| [`cpf_cnpj`](https://crates.io/crates/cpf_cnpj) | Validação de CPF e CNPJ |
| [`validador-br`](https://crates.io/crates/validador-br) | CPF, CNPJ (inclusive alfanumérico), CNS e CNH |
| [`brazilian_utils`](https://crates.io/crates/brazilian_utils) | Validação e formatação de CPF, CNPJ, RENAVAM, Título de Eleitor e mais |

O que falta é **gerar**. Esta crate foca em produção de dados, com API direta por domínio.

### Não afiliada ao crate `faker`

Existe um crate [`faker`](https://crates.io/crates/faker) (0.0.4, de 2016) sem manutenção.
Esta crate é independente: o sufixo `-br` indica o público-alvo, não uma extensão daquele projeto.

## Instalação

```toml
[dependencies]
faker-br = "0.1"
```

O nome do pacote usa hífen, mas o import usa underscore:

```rust
use faker_br::pessoa;
```

## API

> Apenas as funções de nomes em `pessoa` estão implementadas na `v0.1.0`.
> As demais abaixo descrevem a API planejada.

### `documentos`

| Função | Exemplo (`formatado = true`) | Exemplo (`formatado = false`) |
|---|---|---|
| `cpf(formatado: bool) -> String` | `123.456.789-00` | `12345678900` |
| `cnpj(formatado: bool) -> String` | `12.345.678/0001-99` | `12345678000199` |

### `pessoa`

| Função | Retorno |
|---|---|
| `primeiro_nome()` | `&'static str` |
| `sobrenome()` | `&'static str` |
| `nome_completo()` | `String` |
| `email()` | `String` (sem acentos, derivado de nome + sobrenome) — _planejado_ |

### `contato`

| Função | Exemplo |
|---|---|
| `ddd() -> u8` | `11` (apenas DDDs ativos no Brasil) |
| `celular(formatado: bool)` | `(11) 98765-4321` |
| `telefone_fixo(formatado: bool)` | `(11) 3456-7890` |

### `endereco`

| Função | Exemplo |
|---|---|
| `uf() -> &'static str` | `SP` |
| `cidade() -> &'static str` | `Campinas` |
| `cep(formatado: bool)` | `01310-100` / `01310100` |
| `logradouro() -> String` | `Rua das Acácias` |

## Roadmap

- **`0.1.0`** — nomes: `primeiro_nome`, `sobrenome` e `nome_completo`
- **`0.2.0`** — e-mail (folding de acentos) e feature flag `serde` com structs completas (`PessoaFicticia`)
- **`0.3.0`** — CPF e CNPJ com dígitos verificadores válidos
- **`0.4.0`** — contato (DDD, celular, telefone fixo) e endereço (UF, cidade, CEP, logradouro)
- **`0.5.0`** — CNH, Título de Eleitor, PIS, CNPJ alfanumérico e placa Mercosul
- **`0.6.0`** — `#[derive(Falso)]` via macro procedural

## Licença

Licenciado sob [MIT](LICENSE-MIT) ou [Apache-2.0](LICENSE-APACHE), à sua escolha.
