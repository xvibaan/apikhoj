//! Original HOST AI style parser for public-apis README tables.
//! Format facts (MIT licensed upstream): categories are `###` headings,
//! API rows are 5-column tables: API | Description | Auth | HTTPS | CORS.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiEntry {
    pub category: String,
    pub name: String,
    pub url: String,
    pub description: String,
    pub auth: String,
    pub https: bool,
    pub cors: String,
}

fn clean(s: &str) -> String {
    s.trim().trim_matches('`').trim().to_string()
}

/// `[Name](url)` parse karo. Kharab/adhoora link ho to panic ki jagah
/// poora cell naam maan lo aur URL khaali rakho.
/// URL ke andar balanced `()` (jaise Wikipedia links) kat-te nahi.
fn parse_link(cell: &str) -> (String, String) {
    let c = cell.trim();
    if let Some(open) = c.find('[') {
        if let Some(rel) = c[open..].find("](") {
            let close_bracket = open + rel;
            let url_start = close_bracket + 2;
            let mut depth = 1usize;
            for (i, ch) in c[url_start..].char_indices() {
                match ch {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            let name = c[open + 1..close_bracket].trim().to_string();
                            let url = c[url_start..url_start + i].trim().to_string();
                            if name.is_empty() {
                                // `[]()` jaisi khali row ginni nahi jayegi.
                                return (String::new(), String::new());
                            }
                            return (name, url);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    (clean(c), String::new())
}

fn split_cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|c| c.trim().to_string())
        .collect()
}

fn is_separator(cells: &[String]) -> bool {
    !cells.is_empty()
        && cells.iter().all(|c| {
            let c = c.trim();
            !c.is_empty()
                && c.contains('-')
                && c.chars().all(|ch| ch == '-' || ch == ':')
        })
}

fn is_api_header(cells: &[String]) -> bool {
    cells.len() == 5
        && cells[0].eq_ignore_ascii_case("api")
        && cells[1].eq_ignore_ascii_case("description")
        && cells[2].eq_ignore_ascii_case("auth")
        && cells[3].eq_ignore_ascii_case("https")
        && cells[4].eq_ignore_ascii_case("cors")
}

pub fn parse_readme(text: &str) -> Vec<ApiEntry> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut category = String::new();
    let mut in_api_table = false;
    for (idx, line) in lines.iter().enumerate() {
        let t = line.trim();
        if let Some(h) = t.strip_prefix("### ") {
            category = h.trim().to_string();
            in_api_table = false;
            continue;
        }
        if t.starts_with('#') {
            in_api_table = false;
            continue;
        }
        if !t.contains('|') {
            // Khali line ya aam text table khatm kar deta hai, taaki
            // baad wali kisi aur table ki row API na gin li jaye.
            in_api_table = false;
            continue;
        }
        let mut cells = split_cells(t);
        if is_separator(&cells) {
            continue;
        }
        // Header pehchan: agli line separator ho to ye kisi table ka
        // header hai. API header ho tabhi table chalu, warna band —
        // yahi dusri (MCP/sponsored) table ka leak rokta hai.
        let next_is_separator = lines
            .get(idx + 1)
            .map(|n| n.contains('|') && is_separator(&split_cells(n)))
            .unwrap_or(false);
        if next_is_separator {
            in_api_table = is_api_header(&cells);
            continue;
        }
        if cells.len() < 5 {
            continue;
        }
        if cells.len() > 5 {
            // Description me '|' ho to beech wale hisse wapas jodo;
            // aakhri 3 cell Auth/HTTPS/CORS hi rehte hain.
            let tail: Vec<String> = cells.split_off(cells.len() - 3);
            let desc = cells.split_off(1).join(" | ");
            cells.push(desc);
            cells.extend(tail);
        }
        if !in_api_table || category.is_empty() {
            continue;
        }
        let (name, url) = parse_link(&cells[0]);
        if name.is_empty() {
            continue;
        }
        out.push(ApiEntry {
            category: category.clone(),
            name,
            url,
            description: clean(&cells[1]),
            auth: clean(&cells[2]),
            https: clean(&cells[3]).eq_ignore_ascii_case("yes"),
            cors: clean(&cells[4]),
        });
    }
    out
}

pub fn categories(entries: &[ApiEntry]) -> Vec<(String, usize)> {
    let mut v: Vec<(String, usize)> = Vec::new();
    for e in entries {
        if let Some(p) = v.iter_mut().find(|(c, _)| *c == e.category) {
            p.1 += 1;
        } else {
            v.push((e.category.clone(), 1));
        }
    }
    v
}

pub fn search<'a>(entries: &'a [ApiEntry], term: &str) -> Vec<&'a ApiEntry> {
    let q = term.to_lowercase();
    entries.iter().filter(|e| {
        e.name.to_lowercase().contains(&q)
            || e.description.to_lowercase().contains(&q)
            || e.category.to_lowercase().contains(&q)
    }).collect()
}

fn esc(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn to_json(entries: &[ApiEntry]) -> String {
    let mut s = String::from("[\n");
    for (i, e) in entries.iter().enumerate() {
        s.push_str(&format!(
            "  {{\"category\":\"{}\",\"name\":\"{}\",\"url\":\"{}\",\"description\":\"{}\",\"auth\":\"{}\",\"https\":{},\"cors\":\"{}\"}}{}\n",
            esc(&e.category), esc(&e.name), esc(&e.url), esc(&e.description),
            esc(&e.auth), e.https, esc(&e.cors),
            if i + 1 == entries.len() { "" } else { "," }
        ));
    }
    s.push(']');
    s
}
