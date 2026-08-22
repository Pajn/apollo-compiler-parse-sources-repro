//! `ExecutableDocument::parse` returns diagnostics that point into the schema,
//! but its `DiagnosticList` does not carry the schema's sources, so the label
//! locating the schema definition is silently dropped when the diagnostic is
//! rendered. `parse_and_validate` merges the sources and renders both labels.

use apollo_compiler::{ExecutableDocument, Schema};

const SCHEMA: &str = "type Query { user: User }\ntype User { id: ID! }";
const DOCUMENT: &str = "query GetUser { user { id nonExistentField } }";

/// Each source excerpt in a rendered report opens with ariadne's `─[` header.
fn excerpt_count(rendered: &str) -> usize {
    rendered.matches("─[").count()
}

fn main() {
    let schema = Schema::parse_and_validate(SCHEMA, "schema.graphql").unwrap();
    println!(
        "schema.sources holds file ids {:?}\n",
        schema.sources.keys().collect::<Vec<_>>()
    );

    println!("=== ExecutableDocument::parse ===");
    let parse_excerpts = match ExecutableDocument::parse(&schema, DOCUMENT, "query.graphql") {
        Ok(_) => {
            println!("no diagnostics — the repro needs updating");
            0
        }
        Err(with_errors) => {
            let mut n = 0;
            for diagnostic in with_errors.errors.iter() {
                let rendered = diagnostic.to_string();
                print!("{rendered}");
                n = excerpt_count(&rendered);
            }
            n
        }
    };

    println!("\n=== ExecutableDocument::parse_and_validate ===");
    let validate_excerpts =
        match ExecutableDocument::parse_and_validate(&schema, DOCUMENT, "query.graphql") {
            Ok(_) => {
                println!("no diagnostics — the repro needs updating");
                0
            }
            Err(with_errors) => {
                let mut n = 0;
                for diagnostic in with_errors.errors.iter() {
                    let rendered = diagnostic.to_string();
                    print!("{rendered}");
                    n = excerpt_count(&rendered);
                }
                n
            }
        };

    println!("\n=== result ===");
    println!("parse              rendered {parse_excerpts} source excerpt(s)");
    println!("parse_and_validate rendered {validate_excerpts} source excerpt(s)");
    assert_eq!(
        validate_excerpts, 2,
        "expected parse_and_validate to show both the query and the schema"
    );
    assert_eq!(
        parse_excerpts, 1,
        "expected parse to drop the schema label (the bug)"
    );
    println!("\nSame diagnostic, same document. parse silently omits the schema label.");
}
