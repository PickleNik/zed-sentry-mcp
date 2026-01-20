use std::env;

use zed_extension_api::{
    Command, ContextServerId, Extension, Project, Result, node_binary_path, register_extension,
};

struct SentryMcp;

impl Extension for SentryMcp {
    fn new() -> Self {
        Self
    }

    fn context_server_command(&mut self, _: &ContextServerId, _: &Project) -> Result<Command> {
        let npx = if let Some(dir) = node_binary_path()?.strip_suffix("/node") {
            format!("{dir}/npx")
        } else {
            "npx".into()
        };
        dbg!(&npx);

        Ok(Command {
            command: npx,
            args: vec![
                "-y".into(),
                "mcp-remote@latest".into(),
                "https://mcp.sentry.dev/mcp".into(),
            ],
            env: env::vars().collect(),
        })
    }
}

register_extension!(SentryMcp);
