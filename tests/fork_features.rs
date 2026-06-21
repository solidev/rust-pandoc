//! Tests for features added in the solidev fork:
//!   - `No*` variants on `MarkdownExtension` (disable pandoc extensions)
//!   - `set_env()` for injecting environment variables into the pandoc subprocess
//!   - `serde` feature for serializing/deserializing pandoc types

extern crate pandoc;

use pandoc::{InputFormat, MarkdownExtension, OutputFormat, OutputKind};
use std::path::PathBuf;

// ---------------------------------------------------------------------------
// No* MarkdownExtension variants
// ---------------------------------------------------------------------------

#[test]
fn no_extension_variants_display_with_minus_prefix() {
    assert_eq!(MarkdownExtension::NoSmart.to_string(), "-smart");
    assert_eq!(
        MarkdownExtension::NoFencedCodeBlocks.to_string(),
        "-fenced_code_blocks"
    );
    assert_eq!(MarkdownExtension::NoPipeTables.to_string(), "-pipe_tables");
    assert_eq!(MarkdownExtension::NoFootnotes.to_string(), "-footnotes");
    assert_eq!(
        MarkdownExtension::NoTaskLists.to_string(),
        "-task_lists"
    );
    assert_eq!(
        MarkdownExtension::NoRebaseRelativePaths.to_string(),
        "-rebase_relative_paths"
    );
}

#[test]
fn positive_extension_variants_display_with_plus_prefix() {
    assert_eq!(MarkdownExtension::Smart.to_string(), "+smart");
    assert_eq!(
        MarkdownExtension::FencedCodeBlocks.to_string(),
        "+fenced_code_blocks"
    );
    assert_eq!(MarkdownExtension::PipeTables.to_string(), "+pipe_tables");
}

/// The builder should accept No* variants in set_input_format / set_output_format.
#[test]
fn no_extension_accepted_in_format_builder() {
    let mut p = pandoc::new();
    p.add_input("input.md");
    p.set_output(OutputKind::File(PathBuf::from("output.html")));
    p.set_input_format(
        InputFormat::Markdown,
        vec![MarkdownExtension::NoSmart, MarkdownExtension::NoTaskLists],
    );
    p.set_output_format(
        OutputFormat::Html5,
        vec![MarkdownExtension::NoPipeTables],
    );
    // Just verify the builder compiles and holds the values without panicking.
}

/// No* variant for a custom extension name.
#[test]
fn no_other_extension_display() {
    assert_eq!(
        MarkdownExtension::NoOther("my_ext".to_string()).to_string(),
        "-my_ext"
    );
}

// ---------------------------------------------------------------------------
// set_env()
// ---------------------------------------------------------------------------

#[test]
fn set_env_is_stored_in_builder() {
    let mut p = pandoc::new();
    p.add_input("a.md");
    p.set_output(OutputKind::File(PathBuf::from("a.html")));
    // Just ensure the builder accepts multiple env vars without panicking.
    p.set_env("MY_VAR", "hello");
    p.set_env("ANOTHER", "world");
}

#[test]
fn set_env_returns_builder_for_chaining() {
    let mut p = pandoc::new();
    p.add_input("a.md");
    p.set_output(OutputKind::File(PathBuf::from("a.html")));
    p.set_env("A", "1").set_env("B", "2");
}

// ---------------------------------------------------------------------------
// serde feature
// ---------------------------------------------------------------------------

#[cfg(feature = "serde")]
mod serde_tests {
    use pandoc::{
        InputFormat, MarkdownExtension, OutputFormat, PandocOption, PandocRuntimeSystemOption,
    };

    #[test]
    fn output_format_round_trips() {
        let original = OutputFormat::Html5;
        let json = serde_json::to_string(&original).unwrap();
        let restored: OutputFormat = serde_json::from_str(&json).unwrap();
        assert_eq!(format!("{}", original), format!("{}", restored));
    }

    #[test]
    fn input_format_round_trips() {
        let original = InputFormat::Markdown;
        let json = serde_json::to_string(&original).unwrap();
        let restored: InputFormat = serde_json::from_str(&json).unwrap();
        assert_eq!(format!("{}", original), format!("{}", restored));
    }

    #[test]
    fn markdown_extension_round_trips() {
        for ext in [
            MarkdownExtension::Smart,
            MarkdownExtension::PipeTables,
            MarkdownExtension::NoSmart,
            MarkdownExtension::NoPipeTables,
            MarkdownExtension::Other("custom".to_string()),
            MarkdownExtension::NoOther("custom".to_string()),
        ] {
            let expected_display = ext.to_string();
            let json = serde_json::to_string(&ext).unwrap();
            let restored: MarkdownExtension = serde_json::from_str(&json).unwrap();
            assert_eq!(
                expected_display,
                restored.to_string(),
                "round-trip failed for extension originally displaying as '{expected_display}'"
            );
        }
    }

    #[test]
    fn pandoc_option_serializes_to_json() {
        let opt = PandocOption::Standalone;
        let json = serde_json::to_string(&opt).unwrap();
        // Just verify it produces valid JSON.
        assert!(!json.is_empty());
        let _restored: PandocOption = serde_json::from_str(&json).unwrap();
    }

    #[test]
    fn pandoc_runtime_system_option_round_trips() {
        let opt = PandocRuntimeSystemOption::MaximumHeapMemory("512M".to_string());
        let json = serde_json::to_string(&opt).unwrap();
        let restored: PandocRuntimeSystemOption = serde_json::from_str(&json).unwrap();
        assert_eq!(format!("{:?}", opt), format!("{:?}", restored));
    }
}
