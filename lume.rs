//! Tells Zed how to start the language server for Lume, LMY and
//! LMD. Which languages it's for is in `extension.toml`.
//!
//! Zed compiles this to wasm when the extension is rebuilt, and
//! runs whichever `lume` is installed, so a change to the server
//! only needs `lume:install` and a restart of the server.

use zed_extension_api::{
    Command, Extension, LanguageServerId, Result, Worktree, register_extension,
};

struct LumeExtension;

impl Extension for LumeExtension {
    fn new() -> Self {
        LumeExtension
    }

    fn language_server_command(
        &mut self,
        _server: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Command> {
        let lume = worktree
            .which("lume")
            .ok_or("lume isn't installed, run 'lume:install'")?;
        Ok(Command {
            command: lume,
            args: vec!["lsp".to_string()],
            env: worktree.shell_env(),
        })
    }
}

register_extension!(LumeExtension);
