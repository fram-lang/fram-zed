use zed_extension_api as zed;

struct Fram;

impl zed::Extension for Fram {
    fn new() -> Self
    where
        Self: Sized,
    {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        Ok(zed::Command {
            command: worktree
                .which("framls")
                .ok_or_else(|| "framls is not available".to_string())?,
            args: vec![],
            env: worktree.shell_env(),
        })
    }
}

zed::register_extension!(Fram);
