use gpui_component::highlighter::{GrammarConfig, LanguageRegistry};
pub const LANG: &[(&str, &str, &str)] = &[
    ("纯文本", "text", "txt log text csv tsv"),
    ("Rust", "rust", "rs"),
    ("Python", "python", "py pyw"),
    ("JavaScript", "javascript", "js jsx mjs cjs"),
    ("TypeScript", "typescript", "ts tsx mts cts"),
    ("C / C++", "cpp", "c cpp h hpp cc cxx ino"),
    ("C#", "csharp", "cs"),
    ("Java", "java", "java"),
    ("Go", "go", "go"),
    ("Kotlin", "kotlin", "kt kts"),
    ("HTML", "html", "html htm vue svelte"),
    ("CSS", "css", "css"),
    ("JSON", "json", "json jsonl jsonc"),
    ("Markdown", "markdown", "md mdx markdown"),
    ("SQL", "sql", "sql"),
    ("XML", "xml", "xml svg xaml rss"),
    ("PHP", "php", "php"),
    ("YAML", "yaml", "yaml yml"),
    ("TOML", "toml", "toml"),
    ("INI", "ini", "ini cfg conf properties env"),
    ("Shell", "bash", "sh bash zsh"),
    ("PowerShell", "powershell", "ps1 psd1 psm1"),
    ("Ruby", "ruby", "rb"),
    ("Lua", "lua", "lua"),
    ("Swift", "swift", "swift"),
];
pub fn key(lang: &str) -> &'static str {
    LANG.iter().find(|l| l.0 == lang).map_or("text", |l| l.1)
}
pub fn detect(file: &str) -> &'static str {
    let ext = file.rsplit('.').next().unwrap_or("").to_lowercase();
    LANG.iter()
        .find(|l| l.2.split_whitespace().any(|e| e == ext))
        .map_or("纯文本", |l| l.0)
}
pub fn register() {
    let r = LanguageRegistry::singleton();
    for (name, parser, q) in [
        (
            "ini",
            tree_sitter_ini::LANGUAGE,
            tree_sitter_ini::HIGHLIGHTS_QUERY,
        ),
        (
            "xml",
            tree_sitter_xml::LANGUAGE_XML,
            tree_sitter_xml::XML_HIGHLIGHT_QUERY,
        ),
        (
            "powershell",
            tree_sitter_powershell::LANGUAGE,
            tree_sitter_powershell::HIGHLIGHTS_QUERY,
        ),
    ] {
        r.register(
            name,
            &GrammarConfig::new(name, parser.into(), vec![], q, "", ""),
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grammars() {
        register();
        for (label, k, _) in &LANG[1..] {
            assert!(
                LanguageRegistry::singleton()
                    .language(k)
                    .is_some_and(|l| l.has_grammar()),
                "{label}"
            );
        }
        assert_eq!(detect("APP.TSX"), "TypeScript");
    }
}
