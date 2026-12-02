#![warn(missing_docs)]
#![warn(clippy::missing_docs_in_private_items)]

//! A minimal Language Server Protocol (LSP) server for `.pactole` files.
//!
//! Scope of this first implementation: `initialize`/`shutdown`/`exit`
//! lifecycle, `textDocument/didOpen`/`didChange`/`didClose` document
//! synchronization (full-document sync), and `textDocument/publishDiagnostics`
//! for syntax, lowering, include and business diagnostics.
//!
//! When a `journal_file` is configured, `include` resolution prefers
//! currently-open, possibly-unsaved editor buffers over what is on disk (see
//! [`documents::DocumentsSourceLoader`]), and diagnostics published for a
//! previous analysis are cleared for any file no longer covered by the
//! latest one.
//!
//! Validation settings come from the same layered `pactole.toml` files as the
//! CLI (global configuration directory, then the project file next to
//! `journal_file` or at the workspace root), overridden by the
//! `initializationOptions` `validation` key (see [`config`]).
//!
//! Completion for both `.pactole` and tracked `pactole.toml` files (the latter
//! only gets completion; other TOML files are ignored), code actions, hover, navigation (`textDocument/definition`,
//! `textDocument/references`), rename (`textDocument/prepareRename`,
//! `textDocument/rename`) and full-document formatting
//! (`textDocument/formatting`) are supported for editor assistance.
//! Incremental synchronization is not supported yet.

pub mod code_action;
pub mod completion;
pub mod config;
pub(crate) mod config_completion;
pub mod conversion;
pub mod diagnostics;
pub mod documents;
pub mod formatting;
pub mod hover;
pub mod navigation;
pub mod rename;
pub mod server;
