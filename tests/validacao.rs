//! Testes de integração que validam a forma dos dados gerados.

use std::collections::HashSet;

use faker_br::pessoa;

const ITERACOES: usize = 10_000;

#[test]
fn primeiro_nome_should_be_non_empty_without_spaces_or_control_chars() {
    for _ in 0..ITERACOES {
        let nome = pessoa::primeiro_nome();
        assert!(!nome.is_empty(), "primeiro nome não pode ser vazio");
        assert!(
            !nome.contains(' '),
            "primeiro nome não pode ter espaço: {nome:?}"
        );
        assert!(
            !nome.chars().any(char::is_control),
            "primeiro nome não pode ter caractere de controle: {nome:?}"
        );
        assert_eq!(
            nome,
            nome.trim(),
            "primeiro nome não pode ter espaços nas pontas"
        );
    }
}

#[test]
fn sobrenome_should_be_non_empty_without_spaces_or_control_chars() {
    for _ in 0..ITERACOES {
        let sobrenome = pessoa::sobrenome();
        assert!(!sobrenome.is_empty(), "sobrenome não pode ser vazio");
        assert!(
            !sobrenome.contains(' '),
            "sobrenome não pode ter espaço: {sobrenome:?}"
        );
        assert!(
            !sobrenome.chars().any(char::is_control),
            "sobrenome não pode ter caractere de controle: {sobrenome:?}"
        );
        assert_eq!(
            sobrenome,
            sobrenome.trim(),
            "sobrenome não pode ter espaços nas pontas"
        );
    }
}

#[test]
fn nome_completo_should_have_exactly_one_space() {
    for _ in 0..ITERACOES {
        let nome = pessoa::nome_completo();
        assert_eq!(
            nome.matches(' ').count(),
            1,
            "nome completo deve ter exatamente um espaço: {nome:?}"
        );
    }
}

#[test]
fn nome_completo_should_have_two_non_empty_halves_without_edge_spaces() {
    for _ in 0..ITERACOES {
        let nome = pessoa::nome_completo();
        let mut partes = nome.split(' ');
        let primeiro = partes.next().expect("deve existir a primeira parte");
        let sobrenome = partes.next().expect("deve existir a segunda parte");
        assert!(
            partes.next().is_none(),
            "nome completo deve ter só duas partes: {nome:?}"
        );
        assert!(
            !primeiro.is_empty(),
            "primeira metade não pode ser vazia: {nome:?}"
        );
        assert!(
            !sobrenome.is_empty(),
            "segunda metade não pode ser vazia: {nome:?}"
        );
        assert!(
            !nome.starts_with(' '),
            "nome não pode começar com espaço: {nome:?}"
        );
        assert!(
            !nome.ends_with(' '),
            "nome não pode terminar com espaço: {nome:?}"
        );
    }
}

#[test]
fn geradores_should_produce_enough_distinct_values() {
    let mut nomes = HashSet::new();
    let mut sobrenomes = HashSet::new();

    for _ in 0..ITERACOES {
        nomes.insert(pessoa::primeiro_nome());
        sobrenomes.insert(pessoa::sobrenome());
    }

    assert!(
        nomes.len() >= 60,
        "esperado ao menos 60 primeiros nomes distintos, obtido {}",
        nomes.len()
    );
    assert!(
        sobrenomes.len() >= 90,
        "esperado ao menos 90 sobrenomes distintos, obtido {}",
        sobrenomes.len()
    );
}
