use ara1999::grafico::grafico_svg;
use ara1999::nucleo::{all_entries, demo_input, entry_link, parse_input, result_json,
                     search_catalog, SearchInput, CATALOG};
use ara1999::web::PAGE;
use std::io::{BufRead, BufReader, Read, Write};

#[test]
fn catalog_is_exactly_99_without_gaps() {
    assert_eq!(CATALOG.len(), 99);
    let entries = all_entries();
    assert_eq!(entries.len(), 99);
    for (i, e) in entries.iter().enumerate() {
        assert_eq!(e.n, 1900 + i as u32, "gap or reorder at index {}", i);
        assert_eq!(e.port, e.n * 10);
        assert!(!e.name.is_empty() && !e.function.is_empty());
        assert!(["Go", "TypeScript", "Python", "Rust"].contains(&e.lang));
        assert_eq!(entry_link(e.n), format!("https://github.com/allyxzs/ara{}", e.n));
    }
    assert_eq!(entries.first().unwrap().n, 1900);
    assert_eq!(entries.last().unwrap().n, 1998);
}

#[test]
fn demo_and_language_counts() {
    let s = search_catalog(&demo_input()).unwrap();
    assert_eq!(s.count, 99);
    assert_eq!(s.go + s.typescript + s.python + s.rust, 99);
    assert_eq!((s.go, s.typescript, s.python, s.rust), (25, 25, 25, 24));
    let json = result_json(&s);
    assert!(json.contains("\"total\":99"));
    assert!(json.contains("https://github.com/allyxzs/ara1900"));
    assert!(json.contains("https://github.com/allyxzs/ara1998"));
    assert!(!json.contains("ara1999\""));
}

#[test]
fn search_filters_text_and_language() {
    let coffee = search_catalog(&SearchInput { query: "coffee".into(), lang: String::new() }).unwrap();
    assert!(coffee.count >= 1 && coffee.count < 99);
    assert!(coffee.entries.iter().all(|e| {
        e.name.to_lowercase().contains("coffee") || e.function.to_lowercase().contains("coffee")
    }));
    let rust = search_catalog(&SearchInput { query: String::new(), lang: "Rust".into() }).unwrap();
    assert_eq!(rust.count, 24);
    assert!(rust.entries.iter().all(|e| e.lang == "Rust"));
    let by_number = search_catalog(&SearchInput { query: "ara1995".into(), lang: String::new() }).unwrap();
    assert_eq!(by_number.count, 1);
    assert_eq!(by_number.entries[0].name, "Food Origins Timeline");
    assert!(search_catalog(&SearchInput { query: String::new(), lang: "Java".into() }).is_err());
    let parsed = parse_input("{\"query\": \"brunch\", \"lang\": \"Go\"}").unwrap();
    let found = search_catalog(&parsed).unwrap();
    assert_eq!(found.count, 1);
    assert_eq!(found.entries[0].n, 1996);
}

#[test]
fn grafico_deterministic_and_counts() {
    assert_eq!(grafico_svg(), grafico_svg());
    let svg = grafico_svg();
    assert!(svg.contains("<svg"));
    assert!(svg.contains(">25<") && svg.contains(">24<"));
}

fn i18n_keys(segment: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let bytes: Vec<char> = segment.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let mut j = i + 1;
            let mut s = String::new();
            while j < bytes.len() && bytes[j] != '"' {
                if bytes[j] == '\\' { j += 1; }
                if j < bytes.len() { s.push(bytes[j]); j += 1; }
            }
            let mut k = j + 1;
            while k < bytes.len() && bytes[k] == ' ' { k += 1; }
            if k < bytes.len() && bytes[k] == ':' { keys.push(s); }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    keys
}

#[test]
fn page_i18n_parity() {
    let raw = PAGE.split("var I18N=").nth(1).unwrap().split(";\nvar FIELDS").next().unwrap();
    let en = raw.split("\"en\": {").nth(1).unwrap().split("}, \"pt\"").next().unwrap();
    let pt = raw.split("\"pt\": {").nth(1).unwrap().split("}, \"es\"").next().unwrap();
    let es = raw.split("\"es\": {").nth(1).unwrap().split("}}").next().unwrap();
    let (mut a, mut b, mut c) = (i18n_keys(en), i18n_keys(pt), i18n_keys(es));
    a.sort(); b.sort(); c.sort();
    assert_eq!(a, b);
    assert_eq!(a, c);
    assert!(PAGE.contains("localStorage"));
    for lab in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(lab), "{}", lab);
    }
}

#[test]
fn readmes_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, name)).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(text.contains(other), "{} -> {}", name, other);
        }
    }
}

#[test]
fn server_health_and_demo() {
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_ara1999"))
        .arg("serve")
        .env("ARA_PORT", "0")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut line = String::new();
    BufReader::new(stdout).read_line(&mut line).unwrap();
    let port: u16 = line.trim().rsplit(':').next().unwrap().parse().unwrap();
    let get = |path: &str| -> String {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET {} HTTP/1.1\r\nHost: localhost\r\n\r\n", path).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    };
    let health = get("/api/health");
    assert!(health.contains("\"ok\":true"), "{}", health);
    assert!(health.contains("\"agente\":\"ara1999\""), "{}", health);
    let demo = get("/api/demo");
    assert!(demo.contains("\"total\":99"), "{}", demo);
    let _ = child.kill();
}
