# faker-br

[![Crates.io](https://img.shields.io/crates/v/faker-br.svg)](https://crates.io/crates/faker-br)
[![docs.rs](https://docs.rs/faker-br/badge.svg)](https://docs.rs/faker-br)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#licença)

> Geração de dados fictícios brasileiros para testes e *seeding* em Rust — nomes, documentos, contatos, endereços e mais um pouco.

Biblioteca minimalista para produzir dados de teste e *seeding* de bancos de dados
que respeitam os padrões brasileiros: testes de API, *fixtures*, cadastros de
teste e qualquer fluxo que precise de dados fictícios plausíveis. Uma
dependência só (`rand`) e listas estáticas (`&'static [&'static str]`), para
gerar um dado custar pouco e não arrastar nada para o seu build.

Esta crate **apenas gera** dados — não valida documentos nem cadastros de
entrada. Onde a regra brasileira exige dígitos verificadores (CPF, CNPJ), eles
são calculados na geração, então o documento já nasce com o DV correto para o
seu sistema conferir como preferir.

Crate independente, sem afiliação a outros projetos de mesmo nome: o sufixo
`-br` indica o foco no Brasil.

```rust
// Um registro completo e coerente, em uma chamada:
use faker_br::ficticio::Pessoa;

let p = Pessoa::gerar();
println!("{}", p.nome_completo);   // "Maria Silva"
println!("{}", p.email);           // "maria.silva@example.com"
println!("{}", p.cpf);             // "123.456.789-00"
println!("{}", p.telefone);        // "(11) 98765-4321"
println!("{} - {} / {}", p.cidade, p.uf, p.estado); // "Campinas - SP / São Paulo"
println!("{}", p.cep);             // "01310-100"
println!("{} ({} anos)", p.data_nascimento, p.idade); // "14/03/1987 (39 anos)"

let e = faker_br::ficticio::Empresa::gerar();
println!("{}", e.razao_social);    // "Silva Tecnologia LTDA"
println!("{}", e.cnpj);            // "12.345.678/0001-99"
println!("{}", e.telefone);        // "(11) 3456-7890"

// Ou cada gerador de forma independente:
use faker_br::{contato, documentos, endereco, nascimento, pessoa};

let primeiro = pessoa::primeiro_nome();       // "Maria"
let nome = pessoa::nome_completo();           // "Maria Silva"
let (uf, estado) = endereco::uf_e_estado();   // ("SP", "São Paulo")
let (cidade, uf) = endereco::cidade_e_uf();   // ("Campinas", "SP")
let nascimento = nascimento::nascimento();    // 14/03/1987, 39 anos
let cpf = documentos::cpf(true);              // "123.456.789-00"
let cnpj = documentos::cnpj_alfanumerico(true); // "12.ABC.345/01DE-35"
let celular = contato::celular(true);         // "(11) 98765-4321"
let cep = endereco::cep(true);                // "01310-100"
let logradouro = endereco::logradouro();      // "Rua das Acácias"
```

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

### `documentos`

| Função | Exemplo (`formatado = true`) | Exemplo (`formatado = false`) |
|---|---|---|
| `cpf(formatado: bool) -> String` | `123.456.789-00` | `12345678900` |
| `cnpj(formatado: bool) -> String` | `12.345.678/0001-99` | `12345678000199` |
| `cnpj_alfanumerico(formatado: bool) -> String` | `12.ABC.345/01DE-35` | `12ABC34501DE35` |

Os dígitos verificadores são calculados com o algoritmo oficial (módulo 11)
durante a geração. Sequências repetidas como `111.111.111-11` nunca são
emitidas. No CNPJ alfanumérico, o corpo usa `0-9` e `A-Z` e cada caractere
vale `ASCII - 48`; os dois verificadores são numéricos.

### `pessoa`

| Função | Retorno |
|---|---|
| `primeiro_nome()` | `&'static str` |
| `sobrenome()` | `&'static str` |
| `nome_completo()` | `String` |

### `nascimento`

| Função | Retorno |
|---|---|
| `nascimento()` | `Nascimento` com idade entre `IDADE_MINIMA_PADRAO` e `IDADE_MAXIMA_PADRAO` |
| `nascimento_entre(idade_min, idade_max)` | `Nascimento` na faixa pedida (inclusiva) |

`Nascimento` traz `dia`, `mes`, `ano` e `idade` — a idade é calculada a partir da
data em relação a hoje (UTC), nunca sorteada à parte. Implementa `Display` como
`"14/03/1987"`. Limites invertidos são trocados e idades acima de 120 são
limitadas. A aritmética de calendário é interna, sem `chrono`.

### `usuario`

| Função | Exemplo |
|---|---|
| `nome_usuario() -> String` | `ana.souza` (minúsculo, sem acentos) |

### `email`

| Função | Exemplo |
|---|---|
| `nome_email() -> String` | `ana.souza@example.com` |
| `nome_email_com_dominio(dominio: &str) -> String` | `ana.souza@empresa.com.br` |

O endereço reaproveita `usuario::nome_usuario()`, então a parte local nunca sai
acentuada nem com maiúsculas. O domínio definido em `email::DOMINIO_PADRAO` é
`example.com`.

### `contato`

| Função | Exemplo |
|---|---|
| `ddd() -> u8` | `11` (apenas DDDs ativos no Brasil) |
| `celular(formatado: bool)` | `(11) 98765-4321` / `11987654321` |
| `telefone_fixo(formatado: bool)` | `(11) 3456-7890` / `1134567890` |

O DDD sempre acompanha o número, inclusive sem formatação. Celular tem nove
dígitos e começa por `9`; telefone fixo tem oito e começa por `2` a `5`.

### `endereco`

| Função | Exemplo |
|---|---|
| `uf() -> &'static str` | `SP` |
| `estado() -> &'static str` | `São Paulo` |
| `uf_e_estado() -> (&'static str, &'static str)` | `("SP", "São Paulo")` |
| `cidade() -> &'static str` | `Campinas` |
| `cidade_e_uf() -> (&'static str, &'static str)` | `("Campinas", "SP")` |
| `cep(formatado: bool)` | `01310-100` / `01310100` |
| `logradouro() -> String` | `Rua das Acácias` |

`uf()` e `estado()` sorteiam de forma independente: use `uf_e_estado()` ou
`cidade_e_uf()` quando o par precisa ser coerente. O CEP é sorteado dentro das
faixas reais dos Correios para uma UF, então o prefixo indica a região.

### `ficticio`

| Item | Retorno |
|---|---|
| `Pessoa::gerar()` | `Pessoa` completa com todos os campos coerentes |
| `Pessoa::gerar_com(rng)` | o mesmo, com um gerador explícito |

| Campo | Exemplo |
|---|---|
| `primeiro_nome: &'static str` | `Maria` |
| `sobrenome: &'static str` | `Silva` |
| `nome_completo: String` | `Maria Silva` |
| `usuario: String` | `maria.silva` |
| `email: String` | `maria.silva@example.com` |
| `uf: &'static str` | `SP` |
| `estado: &'static str` | `São Paulo` |
| `cidade: &'static str` | `Campinas` |
| `cep: String` | `01310-100` |
| `logradouro: String` | `Rua das Acácias` |
| `ddd: u8` | `11` (do estado de `uf`) |
| `telefone: String` | `(11) 98765-4321` |
| `data_nascimento: String` | `14/03/1987` |
| `idade: u8` | `39` |
| `cpf: String` | `123.456.789-00` |

A struct garante a coerência que as funções soltas não podem dar: `usuario` e
`email` derivam do **mesmo** par nome/sobrenome dos campos `primeiro_nome` e
`sobrenome`; `uf`, `estado`, `cidade`, `cep` e `ddd`/`telefone` vêm do mesmo
estado sorteado; e `idade` é calculada a partir de `data_nascimento`. `Pessoa`
implementa `Display` como `"Maria Silva <maria.silva@example.com>"`.

| Item (`Empresa`) | Retorno |
|---|---|
| `Empresa::gerar()` | `Empresa` completa com todos os campos coerentes |
| `Empresa::gerar_com(rng)` | o mesmo, com um gerador explícito |

| Campo | Exemplo |
|---|---|
| `razao_social: String` | `Silva Tecnologia LTDA` |
| `cnpj: String` | `12.345.678/0001-99` |
| `uf: &'static str` | `SP` |
| `estado: &'static str` | `São Paulo` |
| `cidade: &'static str` | `Campinas` |
| `cep: String` | `01310-100` |
| `logradouro: String` | `Rua das Acácias` |
| `ddd: u8` | `11` (do estado de `uf`) |
| `telefone: String` | `(11) 3456-7890` |

A razão social combina um sobrenome do cadastro com um segmento de atividade,
e `cnpj` é sempre numérico e formatado. Cidade, CEP e telefone são coerentes
com a UF sorteada. `Empresa` implementa `Display` como
`"Silva Tecnologia LTDA <12.345.678/0001-99>"`.

## Licença

Licenciado sob [MIT](LICENSE-MIT) ou [Apache-2.0](LICENSE-APACHE), à sua escolha.
