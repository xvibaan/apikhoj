use apikhoj::{categories, parse_readme, search, to_json};

const SAMPLE: &str = include_str!("../sample.md");

#[test]
fn parses_only_api_tables() {
    let e = parse_readme(SAMPLE);
    assert_eq!(e.len(), 3, "MCP/sponsored tables must be skipped");
}

#[test]
fn fields_and_category() {
    let e = parse_readme(SAMPLE);
    assert_eq!(e[0].category, "Animals");
    assert_eq!(e[0].name, "DummyCats");
    assert_eq!(e[0].url, "https://example.com/cats");
    assert_eq!(e[0].auth, "No");
    assert!(e[0].https);
    assert_eq!(e[1].auth, "apiKey");
    assert!(!e[2].https);
}

#[test]
fn upstream_format_bina_pipe() {
    // Asli upstream header/row bina leading pipe ke hote hain.
    let md = "### Animals\nAPI | Description | Auth | HTTPS | CORS\n---|---|---|---|---\n[DummyCats](https://example.com/cats) | Cat | dog facts | No | Yes | Yes\n";
    let e = parse_readme(md);
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].name, "DummyCats");
    assert_eq!(e[0].description, "Cat | dog facts");
    assert_eq!(e[0].auth, "No");
    assert!(e[0].https);
}

#[test]
fn categories_search_json() {
    let e = parse_readme(SAMPLE);
    assert_eq!(categories(&e), vec![("Animals".to_string(), 2), ("Weather".to_string(), 1)]);
    assert_eq!(search(&e, "rain").len(), 1);
    assert_eq!(search(&e, "ANIMALS").len(), 2);
    let j = to_json(&e);
    assert!(j.contains("\"name\":\"DummyCats\""));
    assert!(j.contains("\"https\":true"));
}

#[test]
fn kharab_link_par_panic_nahi() {
    // Bug 1: "](" pehle aur "[" baad me aaye to purana parser panic
    // karta tha (exit 101). Ab row surakshit skip/parse honi chahiye.
    let md = "### Animals\n| API | Description | Auth | HTTPS | CORS |\n|---|---|---|---|---|\n| ](https://example.com) [Broken | Kharab link | No | Yes | Yes |\n| [Good](https://example.com/good) | Sahi | No | Yes | Yes |\n";
    let e = parse_readme(md);
    assert_eq!(e.len(), 2);
    assert_eq!(e[1].name, "Good");
    assert_eq!(e[1].url, "https://example.com/good");
}

#[test]
fn adhoora_link_bhi_panic_nahi() {
    let md = "### Animals\nAPI | Description | Auth | HTTPS | CORS\n---|---|---|---|---\n[Adhoora](https://example.com | Bina band bracket | No | Yes | Yes\n[]() | Khali | No | Yes | Yes\n";
    let e = parse_readme(md);
    // Crash nahi hona chahiye; khali naam wali row ginni nahi jayegi.
    assert!(e.len() <= 1);
}

#[test]
fn dusri_table_ka_leak_nahi() {
    // Bug 2: ek hi category ke andar dusri (non-API) table aaye to
    // uski rows API nahi ginni chahiye.
    let md = "### Animals\n| API | Description | Auth | HTTPS | CORS |\n|---|---|---|---|---|\n| [DummyCats](https://example.com/cats) | Cat facts | No | Yes | Yes |\n\n| Name | Description | Auth | Transport | Install |\n|---|---|---|---|---|\n| DummyMcp | Leak nahi hona chahiye | No | stdio | x |\n";
    let e = parse_readme(md);
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].name, "DummyCats");
}

#[test]
fn dusri_table_bina_khali_line_ke_bhi_leak_nahi() {
    let md = "### Animals\n| API | Description | Auth | HTTPS | CORS |\n|---|---|---|---|---|\n| [DummyCats](https://example.com/cats) | Cat facts | No | Yes | Yes |\n| Name | Description | Auth | Transport | Install |\n|---|---|---|---|---|\n| DummyMcp | Leak nahi | No | stdio | x |\n";
    let e = parse_readme(md);
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].name, "DummyCats");
}

#[test]
fn chhota_header_aur_url_bracket() {
    let md = "### Animals\napi | description | auth | https | cors\n---|---|---|---|---\n[Wiki](https://example.com/wiki/Cat_(animal)) | Bracket wala URL | No | Yes | Yes\n";
    let e = parse_readme(md);
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].url, "https://example.com/wiki/Cat_(animal)");
}
