# Changelog

Todas as mudanças notáveis neste projeto serão documentadas neste arquivo.

O formato é baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/),
e este projeto adere ao [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [0.1.0] - 2026-12-15

### Adicionado

- Documentos com dígitos verificadores calculados na geração: `cpf`, `cnpj`
  (numérico) e `cnpj_alfanumerico`, com ou sem formatação; sequências repetidas
  como `111.111.111-11` nunca são emitidas.
- Nomes brasileiros: `primeiro_nome`, `sobrenome` e `nome_completo`, a partir
  de listas estáticas.
- Datas de nascimento fictícias (`nascimento`, `nascimento_entre`) com a idade
  derivada da data — sem dependência de `chrono`.
- Identificadores derivados: `nome_usuario` (minúsculo, sem acentos) e
  `nome_email`, com domínio padrão em `email::DOMINIO_PADRAO`.
- Contato: DDDs ativos no Brasil (`ddd`), `celular` (9 dígitos) e
  `telefone_fixo` (8 dígitos), formatados ou limpos.
- Endereço: `uf`/`estado` (27 UFs), `cidade`/`cidade_e_uf`, `cep` sorteado
  dentro das faixas dos Correios por UF e `logradouro`.
- Registros completos e coerentes em `ficticio`: `Pessoa` e `Empresa`, com nome,
  e-mail, documento, telefone e endereço derivados do mesmo sorteio.
- CI com testes (incluindo doctests do README), `fmt`, `clippy -D warnings`,
  documentação e empacotamento; publicação automática no crates.io via tag.

### Notas

- A crate apenas gera dados fictícios: não inclui funções de validação de
  documentos ou cadastros.
- Dependência única: `rand`. O MSRV acompanha a versão estável atual do Rust.

[0.1.0]: https://github.com/Daniel-Dos/faker-br/tree/v0.1.0
