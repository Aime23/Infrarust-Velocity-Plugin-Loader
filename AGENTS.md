# AGENTS.md

## Project overview

Infrarust Velocity Plugin Loader (IVPL) enables Java [Velocity](https://papermc.io/software/velocity) plugins to run inside [Infrarust](https://github.com/Shadowner/Infrarust), a Minecraft reverse proxy written in Rust. The project initializes a JVM, loads plugin JARs, and bridges Velocity's Java API to Infrarust through JNI.

This repository is a Rust workspace using Rust 1.96.0 or newer and Rust edition 2024. It contains handwritten Rust and Java code as well as generated JNI bindings. The project is licensed under AGPL-3.0.

### Architecture

```text
Infrarust
  -> ivpl-loader  (plugin discovery/loading and Infrarust PluginLoader implementation)
  -> ivpl         (Rust <-> Java bridge)
  -> ivpl-java    (custom ProxyServer and class-loading support)
  -> Velocity plugin
```

| Path | Responsibility |
| --- | --- |
| `crates/ivpl-loader` | Implements Infrarust's `PluginLoader` trait, discovers and loads plugins, and initializes the JVM and server bridge. |
| `crates/ivpl` | Contains the main Rust layer between Infrarust and the custom `ProxyServer`, including handwritten JNI implementations and generated bindings. |
| `crates/ivpl-java` | Provides the custom Java `ProxyServer` implementation, embedded JAR loading, and class-loader initialization. |
| `crates/ivpl-java-binding` | Provides JNI bindings and wrappers for `java.*` classes. |
| `crates/ivpl-java-classloader` | Provides the `ByteArrayClassLoader` and Rust support for loading classes from byte arrays. |

### Important source boundaries

- Handwritten Java sources live in `crates/ivpl-java/infrarust-velocity/src/main/java`.
- Handwritten Rust JNI implementations live in `crates/ivpl/src/java/implementation`.
- Generated Rust bindings live in `crates/ivpl/src/java/generated`.
- Binding generator inputs and type mappings live under `crates/ivpl/src/java/implementation/type_map` and the Java sources.
- `vendor/jni-rs`, `vendor/jbindgen`, and `crates/ivpl-java/infrarust-velocity/velocity/source` are Git submodules.

## Setup and build

Run commands from the repository root unless a command states otherwise.

Requirements:

- Rust 1.96.0 or newer
- JDK 21 or newer
- Maven 3.6.x or newer
- Gradle when building Velocity from source
- The provided `jbindgen` fork, available on `PATH`, when regenerating bindings

Initialize the required submodules:

```bash
git submodule update --init --recursive
```

Build the workspace:

```bash
cargo build
```

After changing Java classes or binding type mappings that affect generated Rust code, regenerate the bindings:

```bash
make bindgen
```

## Coding conventions

### General

- Keep changes scoped to the requested task. Read the affected code, its callers, and relevant tests before editing.
- Follow the existing module structure and naming where it does not conflict with these rules. Do not reformat or clean up unrelated code.
- Add or update tests for behavior changes when the affected crate has a suitable test setup.
- Document public contracts and non-obvious decisions. Comments should explain why code behaves a certain way, not restate what the code already says.

### Rust

- Write idiomatic Rust edition 2024 code and format handwritten files with rustfmt.
- Prefer `?` for error propagation and tail expressions over unnecessary explicit `return` statements.
- Use descriptive names, focused modules, and the crate's existing error types.
- Do not introduce new `unwrap()`, `expect()`, `todo!()`, `unimplemented!()`, or panic-based shortcuts in production code. Propagate errors with useful context. If one is genuinely unavoidable, add a comment justifying it and stating the invariant that makes it safe.
- Existing occurrences of these patterns are not examples to copy into new code; leave unrelated occurrences unchanged.

### Java

- Follow standard Java conventions: `PascalCase` for types, `camelCase` for methods and fields, and `UPPER_SNAKE_CASE` for constants.
- Use four-space indentation, same-line opening braces, and explicit imports.
- Match the surrounding file and avoid unrelated formatting changes.

### JNI and unsafe code

- Every `unsafe` block must have a `// SAFETY:` comment explaining the invariants that make the block sound.
- Make JNI thread attachment and reference lifetimes explicit. Keep local references on the thread that created them and use global references for shared or longer-lived objects.
- Do not swallow JNI errors or Java exceptions. Translate them into the appropriate crate error with useful context.
- Document threading and lock requirements, especially where JNI references, global references, or locks interact with async code.

## Generated code and submodules

- Treat `crates/ivpl/src/java/generated` as read-only. Never hand-edit or reformat generated bindings; change the Java sources or type mappings and run `make bindgen` instead.
- If the generator cannot express a required change, update its inputs or ask before making an exception. Do not silently patch generated output.
- Keep generated bindings synchronized with the handwritten Java and Rust code that depends on them.
- Treat Git submodules as external dependencies. Do not edit them or include their changes in a commit unless explicitly requested.
- Do not run formatting commands that rewrite generated or vendored files.

## Verification

Run the checks closest to the changed code first. A change is complete only when the relevant checks pass or any check that could not run is explicitly reported.

For Rust changes, use targeted checks such as:

```bash
cargo fmt --all -- --check
cargo check -p <crate>
cargo test -p <crate>
```

For Java changes in `ivpl-java`, build the Java project:

```bash
make bindgen-java-build
```

Regenerate bindings with `make bindgen` when the Java change affects generated Rust APIs, then run the relevant Rust checks.

For shared or cross-crate changes, run broader workspace checks where the environment supports them:

```bash
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets
```

Never claim that a check passed when it was not run. If JDK, Maven, Gradle, submodules, or another prerequisite prevents verification, report the exact command and the blocker.

## Commit conventions

- Create commits only when explicitly requested. Never commit automatically after a task.
- Make one logical change per commit. Review the diff and exclude unrelated files and submodule changes.
- Use [Conventional Commits](https://www.conventionalcommits.org/):

```text
<type>(<scope>): <summary>
```

- Use a scope when it clarifies the affected area, such as `rust`, `java`, `loader`, `bindings`, or a crate name. Omit the scope for repository-wide changes.
- Common types are `feat`, `fix`, `refactor`, `docs`, `test`, `build`, `ci`, `perf`, and `chore`.
- Write a concise imperative summary in English without a trailing period. Match the capitalization used in the existing history.
- Add a body when the change needs explanation beyond the summary, especially to describe why it was made. Use a `BREAKING CHANGE:` footer for incompatible API changes.

Examples:

```text
feat(rust): Bridge PlayerSettingsChangedEvent
feat(java): Implement ServerConnection and ChannelIdentifier
fix(loader): Propagate plugin instantiation errors
chore: Update generated bindings
```

## Before finishing

- Confirm that callers, tests, and generated bindings are synchronized with the change.
- Confirm that no generated or vendored file was edited directly.
- Report the checks that ran and any that could not run.
- Confirm that the diff contains only task-related changes.
- Do not create a commit unless explicitly asked.
