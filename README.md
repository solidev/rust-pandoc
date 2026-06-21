[![Build Status](https://travis-ci.org/oli-obk/rust-pandoc.svg?branch=master)](https://travis-ci.org/oli-obk/rust-pandoc)

# Fork information

This is a fork of [oli-obk/rust-pandoc](https://github.com/oli-obk/rust-pandoc) (v0.8.11, up to date with upstream as of 2025-11-16), adding the following features:

## Maintenance changes (chore)

- Cargo edition updated from **2021 → 2024**: all implicit-borrow patterns cleaned up (`match *self` removed, redundant `ref` bindings removed).
- `itertools` dependency bumped from **0.14 → 0.15**.
- BARBIER Jean-Matthieu added to crate authors.

## `serde` feature — serialize/deserialize pandoc types

Key public types (`PandocOption`, `OutputFormat`, `InputFormat`, `MarkdownExtension`, `TrackChanges`, `EmailObfuscation`, `Tld`, `PandocRuntimeSystemOption`) implement `serde::Serialize` and `serde::Deserialize` when the optional `serde` feature is enabled:

```toml
[dependencies]
pandoc = { git = "https://github.com/solidev/rust-pandoc", features = ["serde"] }
```

## Environment variable injection

Use `set_env()` to pass custom environment variables to the pandoc subprocess:

```rust
let mut pandoc = pandoc::new();
pandoc.add_input("input.md");
pandoc.set_output(OutputKind::File("output.pdf".to_string()));
pandoc.set_env("HOME", "/custom/home");
pandoc.execute().unwrap();
```

## `No*` variants on `MarkdownExtension`

Every `MarkdownExtension` variant now has a corresponding `No*` variant to explicitly disable that extension (pandoc's `-extension` syntax). For example:

```rust
pandoc.add_option(PandocOption::Ext(
    MarkdownExtension::NoSmart,
));
```

# Instructions

1. [Install pandoc](http://pandoc.org/installing.html)
2. add the pandoc crate to your Cargo.toml

    ```toml
    [dependencies]
    pandoc = "0.8"
   ```

3. create a pandoc builder and execute it

    ```rust
    let mut pandoc = pandoc::new();
    pandoc.add_input("hello_world.md");
    pandoc.set_output(OutputKind::File("hello_world.pdf".to_string()));
    pandoc.execute().unwrap();
    ```

# PDF-output
## Windows specific
install [miktex](http://miktex.org/) or [texlive](https://www.tug.org/texlive/), if your installation paths differ from the default use the `add_latex_path_hint` function to add them to the pandoc builder.

# Common Issues
## file not found errors
use `add_pandoc_path_hint` to add the actual path to pandoc search path. Under windows it can often
be found in `%LOCALAPPDATA%\Pandoc\`, but that path is searched automatically by this crate.
