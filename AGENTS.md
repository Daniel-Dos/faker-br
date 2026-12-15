# Contexto do Projeto: `faker-br`

## 1. Visão Geral
Biblioteca (*crate*) minimalista, rápida e idiomática em **Rust** para gerar dados fictícios seguindo os padrões brasileiros (documentos, nomes, contatos e endereços). O foco é facilitar testes unitários, de integração e de API, *fixtures* e *seeding* de bancos de dados em projetos que operam no contexto do Brasil.

**A crate apenas gera dados — ela não valida nada.** Não deve existir API pública de validação (ex.: `cpf_valido`): a verificação de documentos e cadastros é responsabilidade do sistema consumidor. Nos documentos gerados, os dígitos verificadores são calculados na geração porque isso faz parte de gerar um dado plausível, não de validar entradas.

Crate independente, sem afiliação a outros projetos de nome parecido; o sufixo `-br` indica o foco no Brasil.

## 2. Objetivos e Princípios
* **Zero bloat:** apenas `rand` como dependência. Dependência nova (ex.: `chrono`, `regex`) só com justificativa explícita; por padrão, nada além de `rand`.
* **Performance:** listas de dados como *slices* estáticos (`&'static [&'static str]`), evitando alocações desnecessárias em tempo de execução.
* **Geração plausível:** onde a regra brasileira tem estrutura (dígitos verificadores de CPF/CNPJ, DDDs ativos, faixas de CEP por UF, meses com seus dias), o gerador respeita essa estrutura. Sequências repetidas conhecidas como inválidas (ex.: `111.111.111-11`) nunca são emitidas.
* **API simples e previsível:** funções diretas por domínio, com opção clara entre dado formatado (com pontuação) ou limpo (apenas dígitos/caracteres). Coerência entre campos é responsabilidade de `ficticio`; as funções soltas são independentes por design.
* **Sem `unsafe`:** o crate declara `#![forbid(unsafe_code)]`.

## 3. Estrutura
Um módulo público por domínio em `src/`, mais tabelas estáticas em `dados.rs` e auxiliares privados em `util.rs`:

* `pessoa` — nomes (primeiro nome, sobrenome, nome completo).
* `nascimento` — datas de nascimento e idades derivadas.
* `usuario` — *handles* minúsculos e sem acentos.
* `email` — endereços derivados do usuário.
* `documentos` — CPF e CNPJ (numérico e alfanumérico) com DV calculado.
* `contato` — DDDs, celular e telefone fixo.
* `endereco` — UFs, cidades, CEPs por faixa de UF e logradouros.
* `ficticio` — composição coerente (`Pessoa`, `Empresa`): campos derivados do mesmo sorteio.
* `dados` — *slices* estáticos (nomes, cidades, DDDs, faixas de CEP etc.).
* `util` — privado: normalização de texto e aritmética de calendário.

Testes de integração em `tests/validacao.rs`.

## 4. Convenções Técnicas
* **Documentação:** toda função/tipo público (`pub fn`, `pub struct`, campos e constantes) tem comentários `///` em pt-BR com exemplos executáveis (*doctests*). O bloco de exemplo do `README.md` também compila como doctest (via `ReadmeDoctests` em `lib.rs`) — mudanças no README não podem quebrar esse bloco.
* **Variantes internas com RNG:** cada gerador público tem uma variante `pub(crate)` que recebe `&mut R: RngExt` (ex.: `cpf_com`, `ddd_com_uf`, _`localidade_com`_), usada por `ficticio` para compor registros coerentes com um único sorteio/gerador. Não exponha RNG na API pública.
* **Testes de integração:** em `tests/validacao.rs`, com **oráculos independentes** — a regra (módulo 11, dias por mês, faixas de CEP, DDDs ativos) é reimplementada no teste, nunca chamando o código de produção. Iterações em massa (10.000) sobre formato e validade estrutural.
* **Testes unitários:** apenas para funções `pub(crate)` ou privadas, quando um oráculo independente não basta (ex.: conversões de data, cálculo de DV).
* **MSRV:** acompanha a versão estável atual do Rust (`rust-version` no `Cargo.toml`; somente a versão mais recente é suportada/testada na CI).
* **Licenciamento:** padrão dual `MIT OR Apache-2.0` do ecossistema Rust.

## 5. Verificação
Antes de considerar qualquer mudança pronta:

```bash
cargo fmt --all
cargo test
cargo clippy --all-targets -- -D warnings
cargo doc --no-deps
```

Todos devem passar, com zero avisos.
