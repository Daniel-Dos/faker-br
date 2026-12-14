# Contexto do Projeto: `faker-br`

## 1. Visão Geral
Biblioteca (*crate*) minimalista, rápida e idiomática em **Rust** para geração de dados fictícios e válidos seguindo os padrões brasileiros (documentos, nomes, contatos e endereços). O foco é facilitar testes unitários, de integração e *seeding* de bancos de dados em projetos que operam no contexto do Brasil.

## 2. Objetivos e Princípios
* **Zero bloat:** Apenas `rand` como dependência obrigatória na versão inicial (`v0.1.0`).
* **Performance:** Uso de *slices* estáticos (`&'static [&'static str]`) para listas de nomes e cidades, evitando alocações desnecessárias em tempo de execução.
* **Validade matemática:** Documentos gerados (CPF, CNPJ) devem passar em qualquer algoritmo oficial de validação de dígitos verificadores.
* **API simples e previsível:** Funções diretas por domínio, com opção clara entre dado formatado (com pontuação) ou limpo (apenas dígitos).

## 3. Escopo do MVP (`v0.1.0`)

### Módulos Planejados
1. **`documentos`**
   * `cpf(formatado: bool) -> String` (ex: `"123.456.789-00"` ou `"12345678900"`)
   * `cnpj(formatado: bool) -> String` (ex: `"12.345.678/0001-99"` ou `"12345678000199"`)
2. **`pessoa`**
   * `primeiro_nome() -> &'static str`
   * `sobrenome() -> &'static str`
   * `nome_completo() -> String`
   * `email() -> String` (gerado a partir de um nome/sobrenome aleatório, sem acentos)
3. **`contato`**
   * `ddd() -> u8` (apenas DDDs válidos ativos no Brasil)
   * `celular(formatado: bool) -> String` (padrão 9 dígitos: `(11) 98765-4321`)
   * `telefone_fixo(formatado: bool) -> String` (padrão 8 dígitos: `(11) 3456-7890`)
4. **`endereco`**
   * `uf() -> &'static str` (siglas dos 26 estados + DF)
   * `cidade() -> &'static str`
   * `cep(formatado: bool) -> String` (ex: `"01310-100"` ou `"01310100"`)
   * `logradouro() -> String`

## 4. Arquitetura de Pastas
```text
faker-br/
├── Cargo.toml
├── README.md
├── LICENSE-MIT / LICENSE-APACHE
├── src/
│   ├── lib.rs          # Ponto de entrada, re-exports e documentação principal
│   ├── dados.rs        # Constantes estáticas (nomes, sobrenomes, DDDs, UFs, cidades)
│   ├── documentos.rs   # Geração e cálculo de dígitos verificadores (CPF/CNPJ)
│   ├── pessoa.rs     # Geração de nomes e e-mails
│   ├── contato.rs    # Geração de telefones e DDDs
│   └── endereco.rs     # Geração de CEPs, logradouros e localidades
└── tests/
    └── validacao.rs    # Testes de propriedade/loop validando formato e dígitos
```

## 5. Convenções Técnicas
* **Edição Rust:** `2021` (ou `2024`, garantindo compatibilidade ampla).
* **Documentação:** Todas as funções públicas (`pub fn`) devem possuir comentários `///` com exemplos executáveis (*doctests*).
* **Testes:** Garantir que os dígitos verificadores de CPF/CNPJ não gerem sequências inválidas conhecidas (ex: `111.111.111-11`).
* **Licenciamento:** Padrão dual `MIT OR Apache-2.0` do ecossistema Rust.

## 6. Roadmap Futuro (Pós-MVP)
* **`v0.2.0`:** Suporte opcional via *feature flag* (`serde`) para serialização direta de structs completas (`PessoaFicticia`).
* **`v0.3.0`:** Novos documentos (CNH, Título de Eleitor, PIS, CNPJ alfanumérico) e placa Mercosul.
* **`v0.4.0`:** Integração com `#[derive(Falso)]` via macro procedural.
