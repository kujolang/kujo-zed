use zed_extension_api as zed;

struct Kujo;

impl zed::Extension for Kujo {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let command = worktree.which("kujo").ok_or_else(|| {
            "Install Kujo from https://docs.kujolang.ai/install/ and put kujo on PATH.".to_owned()
        })?;
        Ok(zed::Command {
            command,
            args: vec!["lsp".into()],
            env: Default::default(),
        })
    }
}

zed::register_extension!(Kujo);
