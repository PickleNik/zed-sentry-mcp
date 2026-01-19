use zed_extension_api::{Command, ContextServerId, Extension, Project, Result, register_extension};

struct SentryMcp;

impl Extension for SentryMcp {
    fn new() -> Self {
        Self
    }

    fn context_server_command(&mut self, _: &ContextServerId, _: &Project) -> Result<Command> {
        Ok(Command {
            command: "npx".into(),
            args: vec![
                "-y".into(),
                "mcp-remote@latest".into(),
                "https://mcp.sentry.dev/mcp".into(),
            ],
            env: vec![],
        })
    }
}

register_extension!(SentryMcp);
