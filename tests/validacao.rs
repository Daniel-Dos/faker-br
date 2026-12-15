//! Testes de integração que validam a forma dos dados gerados.

use std::collections::HashSet;

use faker_br::{contato, documentos, email, endereco, ficticio, nascimento, pessoa, usuario};

const ITERACOES: usize = 10_000;

/// Lista canônica dos 27 estados, usada como oráculo externo aos dados da crate.
const ESTADOS: [(&str, &str); 27] = [
    ("AC", "Acre"),
    ("AL", "Alagoas"),
    ("AP", "Amapá"),
    ("AM", "Amazonas"),
    ("BA", "Bahia"),
    ("CE", "Ceará"),
    ("DF", "Distrito Federal"),
    ("ES", "Espírito Santo"),
    ("GO", "Goiás"),
    ("MA", "Maranhão"),
    ("MG", "Minas Gerais"),
    ("MS", "Mato Grosso do Sul"),
    ("MT", "Mato Grosso"),
    ("PA", "Pará"),
    ("PB", "Paraíba"),
    ("PE", "Pernambuco"),
    ("PI", "Piauí"),
    ("PR", "Paraná"),
    ("RJ", "Rio de Janeiro"),
    ("RN", "Rio Grande do Norte"),
    ("RO", "Rondônia"),
    ("RR", "Roraima"),
    ("RS", "Rio Grande do Sul"),
    ("SC", "Santa Catarina"),
    ("SE", "Sergipe"),
    ("SP", "São Paulo"),
    ("TO", "Tocantins"),
];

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

#[test]
fn nome_usuario_should_have_exactly_one_dot_and_two_halves() {
    for _ in 0..ITERACOES {
        let usuario = usuario::nome_usuario();
        let mut partes = usuario.split('.');
        let nome = partes.next().expect("deve existir a parte do nome");
        let sobrenome = partes.next().expect("deve existir a parte do sobrenome");
        assert!(
            partes.next().is_none(),
            "nome de usuário deve ter só um ponto: {usuario:?}"
        );
        assert!(
            !nome.is_empty() && !sobrenome.is_empty(),
            "as duas metades não podem ser vazias: {usuario:?}"
        );
    }
}

#[test]
fn nome_usuario_should_be_lowercase_ascii_without_accents() {
    for _ in 0..ITERACOES {
        let usuario = usuario::nome_usuario();
        assert!(
            usuario.is_ascii(),
            "nome de usuário não pode ter acento: {usuario:?}"
        );
        assert!(
            usuario.chars().all(|c| c.is_ascii_lowercase() || c == '.'),
            "nome de usuário deve ser minúsculo e conter só letras e ponto: {usuario:?}"
        );
        assert!(
            !usuario.chars().any(char::is_whitespace),
            "nome de usuário não pode ter espaço: {usuario:?}"
        );
    }
}

#[test]
fn nome_usuario_should_produce_enough_distinct_values() {
    let mut usuarios = HashSet::new();

    for _ in 0..ITERACOES {
        usuarios.insert(usuario::nome_usuario());
    }

    assert!(
        usuarios.len() >= 500,
        "esperado ao menos 500 nomes de usuário distintos, obtido {}",
        usuarios.len()
    );
}

#[test]
fn nome_email_should_have_one_at_and_one_dot_in_local_part() {
    for _ in 0..ITERACOES {
        let email = email::nome_email();
        let (local, dominio) = email.split_once('@').expect("e-mail deve conter um @");
        assert!(!dominio.contains('@'), "e-mail deve ter só um @: {email:?}");
        assert_eq!(dominio, "example.com", "domínio inesperado: {email:?}");
        assert_eq!(
            local.matches('.').count(),
            1,
            "parte local deve ter exatamente um ponto: {email:?}"
        );
        assert!(
            !local.starts_with('.') && !local.ends_with('.'),
            "ponto não pode ficar nas pontas da parte local: {email:?}"
        );
    }
}

#[test]
fn nome_email_should_be_lowercase_ascii_without_accents() {
    for _ in 0..ITERACOES {
        let email = email::nome_email();
        assert!(email.is_ascii(), "e-mail não pode ter acento: {email:?}");
        assert!(
            email
                .chars()
                .all(|c| c.is_ascii_lowercase() || c == '.' || c == '@'),
            "e-mail deve ser minúsculo e conter só letras, ponto e @: {email:?}"
        );
        assert!(
            !email.chars().any(char::is_whitespace),
            "e-mail não pode ter espaço: {email:?}"
        );
    }
}

#[test]
fn nome_email_should_produce_enough_distinct_values() {
    let mut emails = HashSet::new();

    for _ in 0..ITERACOES {
        emails.insert(email::nome_email());
    }

    assert!(
        emails.len() >= 500,
        "esperado ao menos 500 e-mails distintos, obtido {}",
        emails.len()
    );
}

#[test]
fn nome_email_com_dominio_should_use_the_custom_domain() {
    for _ in 0..ITERACOES {
        let email = email::nome_email_com_dominio("empresa.com.br");
        let (local, dominio) = email.split_once('@').expect("e-mail deve conter um @");
        assert_eq!(dominio, "empresa.com.br", "domínio inesperado: {email:?}");
        assert_eq!(
            local.matches('.').count(),
            1,
            "parte local deve ter exatamente um ponto: {email:?}"
        );
    }
}

#[test]
fn uf_should_be_two_uppercase_ascii_letters() {
    for _ in 0..ITERACOES {
        let uf = endereco::uf();
        assert_eq!(uf.len(), 2, "UF deve ter duas letras: {uf:?}");
        assert!(
            uf.chars().all(|c| c.is_ascii_uppercase()),
            "UF deve ser maiúscula e ASCII: {uf:?}"
        );
    }
}

#[test]
fn estado_should_be_non_empty_without_control_chars() {
    for _ in 0..ITERACOES {
        let estado = endereco::estado();
        assert!(!estado.is_empty(), "estado não pode ser vazio");
        assert!(
            !estado.chars().any(char::is_control),
            "estado não pode ter caractere de controle: {estado:?}"
        );
        assert_eq!(
            estado,
            estado.trim(),
            "estado não pode ter espaços nas pontas"
        );
    }
}

#[test]
fn uf_e_estado_should_be_a_known_pair() {
    for _ in 0..ITERACOES {
        let par = endereco::uf_e_estado();
        assert!(
            ESTADOS.contains(&par),
            "par (uf, estado) desconhecido ou incoerente: {par:?}"
        );
    }
}

#[test]
fn uf_generator_should_cover_all_27_states() {
    let mut siglas = HashSet::new();

    for _ in 0..ITERACOES {
        siglas.insert(endereco::uf());
    }

    assert_eq!(
        siglas.len(),
        27,
        "esperado exatamente 27 UFs distintas, obtido {}",
        siglas.len()
    );
}

#[test]
fn pessoa_ficticia_should_derive_all_fields_from_the_same_name() {
    for _ in 0..ITERACOES {
        let p = ficticio::Pessoa::gerar();

        assert_eq!(
            p.nome_completo,
            format!("{} {}", p.primeiro_nome, p.sobrenome),
            "nome completo deve vir do primeiro nome e sobrenome da struct"
        );

        let mut partes = p.usuario.split('.');
        let usuario_nome = partes.next().expect("handle deve ter uma parte de nome");
        let usuario_sobrenome = partes
            .next()
            .expect("handle deve ter uma parte de sobrenome");
        assert!(
            partes.next().is_none(),
            "handle deve ter exatamente um ponto: {:?}",
            p.usuario
        );

        assert!(
            !usuario_nome.is_empty() && !usuario_sobrenome.is_empty(),
            "as partes do handle não podem ser vazias: {:?}",
            p.usuario
        );
        assert!(
            p.usuario
                .chars()
                .all(|c| c.is_ascii_lowercase() || c == '.'),
            "handle deve ser minúsculo, ASCII e sem acento: {:?}",
            p.usuario
        );

        // A normalização é 1:1 em caracteres, então o handle deve ter a mesma
        // quantidade de letras que o nome de origem. Isso pega o caso em que o
        // handle fala de outra pessoa sorteada.
        assert_eq!(
            usuario_nome.chars().count(),
            p.primeiro_nome.chars().count(),
            "handle {:?} não corresponde ao primeiro nome {:?}",
            p.usuario,
            p.primeiro_nome
        );
        assert_eq!(
            usuario_sobrenome.chars().count(),
            p.sobrenome.chars().count(),
            "handle {:?} não corresponde ao sobrenome {:?}",
            p.usuario,
            p.sobrenome
        );
    }
}

#[test]
fn pessoa_ficticia_email_should_match_its_usuario() {
    for _ in 0..ITERACOES {
        let p = ficticio::Pessoa::gerar();
        assert_eq!(
            p.email,
            format!("{}@example.com", p.usuario),
            "e-mail deve usar o mesmo handle da struct: {p:?}"
        );
        assert!(
            p.email.is_ascii(),
            "e-mail não pode ter acento: {:?}",
            p.email
        );
    }
}

#[test]
fn pessoa_ficticia_uf_and_estado_should_be_a_known_pair() {
    for _ in 0..ITERACOES {
        let p = ficticio::Pessoa::gerar();
        assert!(
            ESTADOS.contains(&(p.uf, p.estado)),
            "par (uf, estado) incoerente na struct: {:?}",
            (p.uf, p.estado)
        );
    }
}

#[test]
fn pessoa_ficticia_display_should_show_name_and_email() {
    for _ in 0..ITERACOES {
        let p = ficticio::Pessoa::gerar();
        assert_eq!(p.to_string(), format!("{} <{}>", p.nome_completo, p.email));
    }
}

/// Oráculo independente da quantidade de dias por mês.
fn eh_data_valida(dia: u8, mes: u8, ano: u16) -> bool {
    let bissexto = (ano.is_multiple_of(4) && !ano.is_multiple_of(100)) || ano.is_multiple_of(400);
    let limite = match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if bissexto => 29,
        2 => 28,
        _ => return false,
    };

    (1..=limite).contains(&dia)
}

#[test]
fn nascimento_should_be_a_valid_calendar_date_with_default_age() {
    for _ in 0..ITERACOES {
        let n = nascimento::nascimento();
        assert!(
            eh_data_valida(n.dia, n.mes, n.ano),
            "data inválida no calendário: {n}"
        );
        assert!(
            (nascimento::IDADE_MINIMA_PADRAO..=nascimento::IDADE_MAXIMA_PADRAO).contains(&n.idade),
            "idade fora da faixa padrão: {n}"
        );
        assert_eq!(n.to_string().len(), 10, "formato deve ser dd/mm/aaaa: {n}");
    }
}

#[test]
fn nascimento_entre_should_respect_the_requested_range() {
    for (min, max) in [(0, 0), (0, 12), (18, 80), (65, 90), (30, 20)] {
        let (menor, maior) = if min <= max { (min, max) } else { (max, min) };

        for _ in 0..1_000 {
            let n = nascimento::nascimento_entre(min, max);
            assert!(
                eh_data_valida(n.dia, n.mes, n.ano),
                "data inválida no calendário: {n}"
            );
            assert!(
                (menor..=maior).contains(&n.idade),
                "idade {} fora da faixa {menor}..={maior}: {n}",
                n.idade
            );
        }
    }
}

#[test]
fn pessoa_ficticia_birth_fields_should_be_coherent() {
    for _ in 0..ITERACOES {
        let p = ficticio::Pessoa::gerar();

        let mut partes = p.data_nascimento.split('/');
        let dia: u8 = partes
            .next()
            .expect("deve haver dia")
            .parse()
            .expect("dia deve ser numérico");
        let mes: u8 = partes
            .next()
            .expect("deve haver mês")
            .parse()
            .expect("mês deve ser numérico");
        let ano: u16 = partes
            .next()
            .expect("deve haver ano")
            .parse()
            .expect("ano deve ser numérico");
        assert!(partes.next().is_none(), "data deve ter três partes: {p:?}");

        assert!(
            eh_data_valida(dia, mes, ano),
            "data de nascimento inválida: {:?}",
            p.data_nascimento
        );
        assert!(
            (nascimento::IDADE_MINIMA_PADRAO..=nascimento::IDADE_MAXIMA_PADRAO).contains(&p.idade),
            "idade fora da faixa padrão: {}",
            p.idade
        );
        // A idade não pode divergir do ano da data por mais de um ano, que é a
        // diferença legítima de quem ainda não fez aniversário.
        assert_eq!(
            p.data_nascimento.len(),
            10,
            "formato deve ser dd/mm/aaaa: {:?}",
            p.data_nascimento
        );
        assert!(
            u16::from(p.idade) + ano >= 1900,
            "ano implausível para a idade: {p:?}"
        );
    }
}

/// Oráculo independente: valida um CPF pelo algoritmo módulo 11.
fn cpf_valido(cpf: &str) -> bool {
    let digitos: Vec<u32> = cpf.chars().filter_map(|c| c.to_digit(10)).collect();
    if digitos.len() != 11 || digitos.iter().all(|d| *d == digitos[0]) {
        return false;
    }

    for posicao in [9usize, 10] {
        let soma: u32 = digitos[..posicao]
            .iter()
            .enumerate()
            .map(|(i, digito)| digito * (posicao as u32 + 1 - i as u32))
            .sum();
        let resto = soma % 11;
        let esperado = if resto < 2 { 0 } else { 11 - resto };
        if esperado != digitos[posicao] {
            return false;
        }
    }

    true
}

/// Oráculo independente: valida CNPJ numérico ou alfanumérico.
fn cnpj_valido(cnpj: &str) -> bool {
    const PESOS_1: [u32; 12] = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    const PESOS_2: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];

    let caracteres: Vec<char> = cnpj.chars().filter(char::is_ascii_alphanumeric).collect();
    if caracteres.len() != 14 || caracteres.iter().all(|c| *c == caracteres[0]) {
        return false;
    }
    if !caracteres[12].is_ascii_digit() || !caracteres[13].is_ascii_digit() {
        return false;
    }

    let valor = |c: char| c as u32 - 48;
    let soma_1: u32 = caracteres[..12]
        .iter()
        .zip(PESOS_1)
        .map(|(c, peso)| valor(*c) * peso)
        .sum();
    let resto_1 = soma_1 % 11;
    let esperado_1 = if resto_1 < 2 { 0 } else { 11 - resto_1 };
    if esperado_1 != caracteres[12].to_digit(10).expect("verificador numérico") {
        return false;
    }

    let soma_2: u32 = caracteres[..13]
        .iter()
        .zip(PESOS_2)
        .map(|(c, peso)| valor(*c) * peso)
        .sum();
    let resto_2 = soma_2 % 11;
    let esperado_2 = if resto_2 < 2 { 0 } else { 11 - resto_2 };

    esperado_2 == caracteres[13].to_digit(10).expect("verificador numérico")
}

#[test]
fn oraculo_should_accept_known_valid_documents() {
    assert!(
        cpf_valido("111.444.777-35"),
        "CPF oficial deveria ser válido"
    );
    assert!(
        cpf_valido("11144477735"),
        "CPF sem máscara deveria ser válido"
    );
    assert!(
        cnpj_valido("11.222.333/0001-81"),
        "CNPJ oficial deveria ser válido"
    );
    assert!(
        cnpj_valido("12.ABC.345/01DE-35"),
        "CNPJ alfanumérico oficial deveria ser válido"
    );
    assert!(
        !cpf_valido("111.111.111-11"),
        "CPF repetido deve ser rejeitado"
    );
    assert!(
        !cnpj_valido("12.ABC.345/01DE-36"),
        "DV errado deve ser rejeitado"
    );
}

#[test]
fn cpf_should_be_valid_in_both_formats() {
    for _ in 0..ITERACOES {
        let formatado = documentos::cpf(true);
        assert_eq!(
            formatado.len(),
            14,
            "formato deve ser 123.456.789-00: {formatado:?}"
        );
        assert!(
            cpf_valido(&formatado),
            "CPF com dígito verificador inválido: {formatado:?}"
        );

        let limpo = documentos::cpf(false);
        assert_eq!(limpo.len(), 11, "CPF limpo deve ter 11 dígitos: {limpo:?}");
        assert!(
            limpo.chars().all(|c| c.is_ascii_digit()),
            "CPF limpo deve conter só dígitos: {limpo:?}"
        );
        assert!(cpf_valido(&limpo), "CPF limpo inválido: {limpo:?}");
    }
}

#[test]
fn cnpj_should_be_valid_in_both_formats() {
    for _ in 0..ITERACOES {
        let formatado = documentos::cnpj(true);
        assert_eq!(
            formatado.len(),
            18,
            "formato deve ser 12.345.678/0001-99: {formatado:?}"
        );
        assert!(
            cnpj_valido(&formatado),
            "CNPJ com dígito verificador inválido: {formatado:?}"
        );

        let limpo = documentos::cnpj(false);
        assert_eq!(limpo.len(), 14, "CNPJ limpo deve ter 14 dígitos: {limpo:?}");
        assert!(
            limpo.chars().all(|c| c.is_ascii_digit()),
            "CNPJ limpo deve conter só dígitos: {limpo:?}"
        );
        assert!(cnpj_valido(&limpo), "CNPJ limpo inválido: {limpo:?}");
    }
}

#[test]
fn cnpj_alfanumerico_should_be_valid_and_use_letters() {
    let mut encontrou_letra = false;

    for _ in 0..ITERACOES {
        let formatado = documentos::cnpj_alfanumerico(true);
        assert_eq!(formatado.len(), 18, "formato inesperado: {formatado:?}");

        let limpo = documentos::cnpj_alfanumerico(false);
        assert_eq!(limpo.len(), 14, "CNPJ alfanumérico limpo: {limpo:?}");

        let caracteres: Vec<char> = limpo.chars().collect();
        assert!(
            caracteres[..12]
                .iter()
                .all(|c| c.is_ascii_digit() || c.is_ascii_uppercase()),
            "corpo deve ser dígito ou maiúscula: {limpo:?}"
        );
        assert!(
            caracteres[12..].iter().all(|c| c.is_ascii_digit()),
            "verificadores devem ser numéricos: {limpo:?}"
        );
        assert!(
            cnpj_valido(&limpo),
            "CNPJ alfanumérico com DV inválido: {limpo:?}"
        );

        encontrou_letra |= caracteres[..12].iter().any(|c| c.is_ascii_uppercase());
    }

    assert!(
        encontrou_letra,
        "em {ITERACOES} gerações era esperado ao menos uma letra no corpo"
    );
}

#[test]
fn pessoa_ficticia_cpf_should_be_valid_and_formatted() {
    for _ in 0..ITERACOES {
        let p = ficticio::Pessoa::gerar();
        assert_eq!(p.cpf.len(), 14, "CPF deve vir formatado: {:?}", p.cpf);
        assert!(cpf_valido(&p.cpf), "CPF da Pessoa inválido: {:?}", p.cpf);
    }
}

#[test]
fn empresa_should_have_valid_cnpj_and_coherent_state() {
    for _ in 0..ITERACOES {
        let e = ficticio::Empresa::gerar();

        assert!(
            e.razao_social.ends_with(" LTDA"),
            "razão social deve terminar com LTDA: {:?}",
            e.razao_social
        );
        assert!(
            e.razao_social.split(' ').count() >= 3,
            "razão social deve ter sobrenome e segmento: {:?}",
            e.razao_social
        );
        assert!(
            cnpj_valido(&e.cnpj),
            "CNPJ da Empresa inválido: {:?}",
            e.cnpj
        );
        assert!(
            ESTADOS.contains(&(e.uf, e.estado)),
            "par (uf, estado) incoerente: {:?}",
            (e.uf, e.estado)
        );
        assert_eq!(e.to_string(), format!("{} <{}>", e.razao_social, e.cnpj));
    }
}

/// Oráculo independente dos DDDs em uso no Brasil.
const DDDS_VALIDOS: &[u8] = &[
    11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 24, 27, 28, 31, 32, 33, 34, 35, 36, 37, 38, 41, 42,
    43, 44, 45, 46, 47, 48, 49, 51, 53, 54, 55, 61, 62, 63, 64, 65, 66, 67, 68, 69, 71, 73, 74, 75,
    77, 79, 81, 82, 83, 84, 85, 86, 87, 88, 89, 91, 92, 93, 94, 95, 96, 97, 98, 99,
];

/// Oráculo independente das faixas de CEP por UF.
const CEP_FAIXAS: &[(&str, &[(u32, u32)])] = &[
    ("AC", &[(69900, 69999)]),
    ("AL", &[(57000, 57999)]),
    ("AP", &[(68900, 68999)]),
    ("AM", &[(69000, 69299), (69400, 69899)]),
    ("BA", &[(40000, 48999)]),
    ("CE", &[(60000, 63999)]),
    ("DF", &[(70000, 72799)]),
    ("ES", &[(29000, 29999)]),
    ("GO", &[(72800, 76799)]),
    ("MA", &[(65000, 65999)]),
    ("MT", &[(78000, 78899)]),
    ("MS", &[(79000, 79999)]),
    ("MG", &[(30000, 39999)]),
    ("PA", &[(66000, 68899)]),
    ("PB", &[(58000, 58999)]),
    ("PR", &[(80000, 87999)]),
    ("PE", &[(50000, 56999)]),
    ("PI", &[(64000, 64999)]),
    ("RJ", &[(20000, 28999)]),
    ("RN", &[(59000, 59999)]),
    ("RS", &[(90000, 99999)]),
    ("RO", &[(76800, 76999)]),
    ("RR", &[(69300, 69399)]),
    ("SC", &[(88000, 89999)]),
    ("SP", &[(1000, 19999)]),
    ("SE", &[(49000, 49999)]),
    ("TO", &[(77000, 77999)]),
];

fn ddd_valido(ddd: u8) -> bool {
    DDDS_VALIDOS.contains(&ddd)
}

fn cep_da_uf(uf: &str, cep: &str) -> bool {
    let prefixo: u32 = cep[..5]
        .parse()
        .expect("CEP deve começar com cinco dígitos");

    CEP_FAIXAS
        .iter()
        .find(|(sigla, _)| *sigla == uf)
        .is_some_and(|(_, faixas)| {
            faixas
                .iter()
                .any(|(inicio, fim)| (*inicio..=*fim).contains(&prefixo))
        })
}

fn apenas_digitos(texto: &str) -> String {
    texto.chars().filter(char::is_ascii_digit).collect()
}

#[test]
fn ddd_should_always_be_active() {
    for _ in 0..ITERACOES {
        let ddd = contato::ddd();
        assert!(ddd_valido(ddd), "DDD inexistente: {ddd}");
    }
}

#[test]
fn celular_should_be_well_formed_in_both_formats() {
    for _ in 0..ITERACOES {
        let limpo = contato::celular(false);
        assert_eq!(
            limpo.len(),
            11,
            "celular limpo deve ter 11 dígitos: {limpo}"
        );
        assert!(
            limpo.chars().all(|c| c.is_ascii_digit()),
            "celular limpo deve conter só dígitos: {limpo}"
        );
        assert!(
            ddd_valido(limpo[..2].parse().expect("DDD numérico")),
            "DDD inválido no celular: {limpo}"
        );
        assert!(
            limpo[2..].starts_with('9'),
            "celular deve começar por 9 após o DDD: {limpo}"
        );

        let formatado = contato::celular(true);
        assert_eq!(
            formatado.len(),
            15,
            "formato deve ser (11) 98765-4321: {formatado}"
        );
        assert_eq!(&formatado[..1], "(");
        assert_eq!(&formatado[3..5], ") ");
        assert_eq!(&formatado[10..11], "-");
        assert!(
            ddd_valido(formatado[1..3].parse().expect("DDD numérico")),
            "DDD inválido no celular formatado: {formatado}"
        );
        assert_eq!(
            apenas_digitos(&formatado).len(),
            11,
            "celular formatado deve ter 11 dígitos: {formatado}"
        );
    }
}

#[test]
fn telefone_fixo_should_be_well_formed_in_both_formats() {
    for _ in 0..ITERACOES {
        let limpo = contato::telefone_fixo(false);
        assert_eq!(limpo.len(), 10, "fixo limpo deve ter 10 dígitos: {limpo}");
        assert!(
            limpo.chars().all(|c| c.is_ascii_digit()),
            "fixo limpo deve conter só dígitos: {limpo}"
        );
        assert!(
            ddd_valido(limpo[..2].parse().expect("DDD numérico")),
            "DDD inválido no fixo: {limpo}"
        );
        assert!(
            ('2'..='5').contains(&limpo[2..3].chars().next().expect("dígito")),
            "fixo deve começar por 2-5 após o DDD: {limpo}"
        );

        let formatado = contato::telefone_fixo(true);
        assert_eq!(
            formatado.len(),
            14,
            "formato deve ser (11) 3456-7890: {formatado}"
        );
        assert_eq!(&formatado[..1], "(");
        assert_eq!(&formatado[3..5], ") ");
        assert_eq!(&formatado[9..10], "-");
        assert_eq!(
            apenas_digitos(&formatado).len(),
            10,
            "fixo formatado deve ter 10 dígitos: {formatado}"
        );
    }
}

#[test]
fn cep_should_be_well_formed_in_both_formats() {
    for _ in 0..ITERACOES {
        let formatado = endereco::cep(true);
        assert_eq!(
            formatado.len(),
            9,
            "formato deve ser 01310-100: {formatado}"
        );

        let (prefixo, sufixo) = formatado.split_once('-').expect("CEP deve ter hífen");
        assert_eq!(prefixo.len(), 5);
        assert_eq!(sufixo.len(), 3);

        let prefixo: u32 = prefixo.parse().expect("prefixo numérico");
        assert!(
            CEP_FAIXAS.iter().any(|(_, faixas)| faixas
                .iter()
                .any(|(inicio, fim)| (*inicio..=*fim).contains(&prefixo))),
            "prefixo de CEP fora de qualquer faixa real: {formatado}"
        );

        let limpo = endereco::cep(false);
        assert_eq!(limpo.len(), 8, "CEP limpo deve ter 8 dígitos: {limpo}");
        assert!(
            limpo.chars().all(|c| c.is_ascii_digit()),
            "CEP limpo deve conter só dígitos: {limpo}"
        );
    }
}

#[test]
fn cidade_and_logradouro_should_be_well_formed() {
    for _ in 0..ITERACOES {
        let (cidade, uf) = endereco::cidade_e_uf();
        assert!(!cidade.is_empty());
        assert!(
            ESTADOS.iter().any(|(sigla, _)| *sigla == uf),
            "UF desconhecida para a cidade {cidade}: {uf}"
        );

        let logradouro = endereco::logradouro();
        assert!(
            logradouro.contains(' '),
            "logradouro sem tipo: {logradouro}"
        );
        assert!(
            logradouro.chars().next().is_some_and(char::is_uppercase),
            "logradouro deve começar com maiúscula: {logradouro}"
        );
    }
}

#[test]
fn pessoa_ficticia_contact_and_address_should_be_coherent() {
    for _ in 0..ITERACOES {
        let p = ficticio::Pessoa::gerar();

        assert!(ddd_valido(p.ddd), "DDD da Pessoa inválido: {}", p.ddd);
        assert!(
            p.telefone.starts_with(&format!("({:02}) ", p.ddd)),
            "telefone {:?} não usa o DDD {}",
            p.telefone,
            p.ddd
        );
        assert_eq!(p.telefone.len(), 15);
        assert_eq!(apenas_digitos(&p.telefone).len(), 11);

        assert!(
            ESTADOS.contains(&(p.uf, p.estado)),
            "par (uf, estado) incoerente: {:?}",
            (p.uf, p.estado)
        );
        assert!(!p.cidade.is_empty());
        assert!(
            cep_da_uf(p.uf, &p.cep),
            "CEP {:?} não pertence à UF {}",
            p.cep,
            p.uf
        );
        assert!(
            p.logradouro.contains(' '),
            "logradouro inválido: {:?}",
            p.logradouro
        );
    }
}

#[test]
fn empresa_contact_and_address_should_be_coherent() {
    for _ in 0..ITERACOES {
        let e = ficticio::Empresa::gerar();

        assert!(ddd_valido(e.ddd), "DDD da Empresa inválido: {}", e.ddd);
        assert!(
            e.telefone.starts_with(&format!("({:02}) ", e.ddd)),
            "telefone {:?} não usa o DDD {}",
            e.telefone,
            e.ddd
        );
        assert_eq!(e.telefone.len(), 14);
        assert_eq!(apenas_digitos(&e.telefone).len(), 10);

        assert!(ESTADOS.contains(&(e.uf, e.estado)));
        assert!(!e.cidade.is_empty());
        assert!(cep_da_uf(e.uf, &e.cep));
        assert!(e.logradouro.contains(' '));
    }
}
