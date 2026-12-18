# Kujo for Zed

Open a `.kujo` file to get syntax highlighting, bracket matching, automatic indentation and an outline of functions, structs and enums. The extension runs the local `kujo lsp` server for completion, hover, diagnostics and navigation.

## Install from source

1. [Install Kujo](https://docs.kujolang.ai/install/) and confirm that `kujo lsp --help` works in your terminal.
2. Install Rust through rustup and run `rustup target add wasm32-wasip2`.
3. Run `git clone https://github.com/kujolang/kujo-zed.git`.
4. In Zed, run **zed: install dev extension** from the command palette and select the cloned folder. The first build needs network access to fetch the pinned grammar and build tools.

Save this as `hello.kujo`. Check that the language mode is Kujo, then hover over the call to see its signature.

```kujo
func greet(name) {
    print("Hello, " + name)
}
greet("Kujo")
```

If the server cannot start, check that Zed can find the same Kujo executable as your shell. The extension does not download a runtime or run your script.

## Development

Run `cargo fmt --check` and `cargo build --locked --release --target wasm32-wasip2`. The [grammar](https://github.com/kujolang/tree-sitter-kujo) is pinned in extension.toml. Validate queries with the Tree-sitter CLI from the pinned grammar checkout before testing in Zed.
