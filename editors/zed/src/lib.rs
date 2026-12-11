//! Zed extension for glslint. It starts `glslint lsp` for GLSL files and for the
//! shaders embedded in JS/TS tagged templates.

use zed_extension_api::{self as zed, LanguageServerId, Result, Worktree};

struct Glslint;

impl zed::Extension for Glslint {
    fn new() -> Self {
        Glslint
    }

    // Zed applies the `lsp.glslint.binary` setting itself. A `path` there bypasses
    // this function, and its `arguments` and `env` override the ones returned here.
    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        let command = worktree.which("glslint").ok_or(
            "glslint is not on PATH: install it with `brew install johncarmack1984/tap/glslint` \
             or `cargo install glslint`, or set lsp.glslint.binary.path with \"arguments\": [\"lsp\"]",
        )?;
        Ok(zed::Command {
            command,
            args: vec!["lsp".into()],
            env: Vec::new(),
        })
    }
}

// The macro defines the `init-extension` export as a `pub fn`. A private module
// keeps it out of the crate's Rust API; the wasm export doesn't depend on that.
mod register {
    zed_extension_api::register_extension!(super::Glslint);
}
