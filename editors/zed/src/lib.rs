use zed_extension_api as zed;

struct Zidren;

impl zed::Extension for Zidren {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let command = worktree
            .which("zidren")
            .ok_or("Install the Zidren CLI and add it to PATH to enable language features.")?;
        Ok(zed::Command {
            command,
            args: vec!["lsp".into()],
            env: Default::default(),
        })
    }
}

zed::register_extension!(Zidren);
