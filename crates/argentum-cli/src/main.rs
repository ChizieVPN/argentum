//! Temporary console front-end for `argentum-core`.
//!
//! It exists so the core logic can be exercised without the CEF shell:
//!
//! ```text
//! argentum-cli "rust browser"
//! argentum-cli --import-bookmarks ~/Downloads/bookmarks.html
//! ```
//!
//! The CEF shell (M0) replaces this binary; nothing here is meant to be
//! long-lived UI.

use std::env;
use std::fs;
use std::process::ExitCode;

use argentum_core::{
    parse_bookmarks_html, parse_bookmarks_json, resolve, BookmarkStore, ImportedBookmark,
    Navigation, SearchEngine,
};

const USAGE: &str = "\
argentum-cli — console front-end for argentum-core

USAGE:
    argentum-cli <input>                        Resolve address-bar input
    argentum-cli --engine <name> <input>        Resolve with a specific engine
    argentum-cli --engines                      List the supported search engines
    argentum-cli --import-bookmarks <file>      Parse a Chrome Bookmarks file
                                                (JSON profile or HTML export)
    argentum-cli --help                         Show this help

ENGINES:
    google (default), duckduckgo, brave, yandex, startpage
";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }

    let mut engine = SearchEngine::default();
    let mut input_parts: Vec<String> = Vec::new();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--engine" | "-e" => {
                let Some(name) = args.get(index + 1) else {
                    eprintln!("error: --engine needs a value");
                    return ExitCode::FAILURE;
                };
                let Some(parsed) = SearchEngine::from_name(name) else {
                    eprintln!("error: unknown engine {name:?}");
                    return ExitCode::FAILURE;
                };
                engine = parsed;
                index += 2;
            }
            "--engines" => {
                for candidate in SearchEngine::ALL {
                    println!(
                        "{:<11} {}",
                        candidate.name(),
                        candidate.query_url("rust browser")
                    );
                }
                return ExitCode::SUCCESS;
            }
            "--import-bookmarks" => {
                let Some(path) = args.get(index + 1) else {
                    eprintln!("error: --import-bookmarks needs a file path");
                    return ExitCode::FAILURE;
                };
                return import_bookmarks(path);
            }
            other => {
                input_parts.push(other.to_string());
                index += 1;
            }
        }
    }

    let input = input_parts.join(" ");
    let navigation = resolve(&input, engine);
    match &navigation {
        Navigation::Empty => {
            eprintln!("(nothing to do: the input is empty)");
            ExitCode::FAILURE
        }
        Navigation::Url(_) => {
            println!("url     {}", navigation.target().unwrap_or_default());
            ExitCode::SUCCESS
        }
        Navigation::Search { query, engine } => {
            println!(
                "search  {}  [{}]  query={query:?}",
                navigation.target().unwrap_or_default(),
                engine.name()
            );
            ExitCode::SUCCESS
        }
    }
}

fn import_bookmarks(path: &str) -> ExitCode {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("error: cannot read {path}: {err}");
            return ExitCode::FAILURE;
        }
    };

    let parsed = if text.trim_start().starts_with('{') {
        parse_bookmarks_json(&text)
    } else {
        parse_bookmarks_html(&text)
    };

    let items: Vec<ImportedBookmark> = match parsed {
        Ok(items) => items,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::FAILURE;
        }
    };

    println!("recognised {} bookmark(s)", items.len());
    for item in items.iter().take(10) {
        match &item.folder {
            Some(folder) => println!("  [{folder}] {} -> {}", item.title, item.url),
            None => println!("  {} -> {}", item.title, item.url),
        }
    }
    if items.len() > 10 {
        println!("  … and {} more", items.len() - 10);
    }

    let mut store = BookmarkStore::new();
    let added = store.import_chrome(&items);
    println!(
        "stored {added} unique bookmark(s), skipped {} duplicate(s)",
        items.len() - added
    );
    if !store.folders().is_empty() {
        println!("folders: {}", store.folders().join(", "));
    }
    ExitCode::SUCCESS
}
