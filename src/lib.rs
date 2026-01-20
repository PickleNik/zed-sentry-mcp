use std::env;

use schemars::{JsonSchema, schema_for};
use serde::Deserialize;
use zed_extension_api::{
    Command, ContextServerConfiguration, ContextServerId, Extension, Project, Result,
    node_binary_path, register_extension, settings::ContextServerSettings,
};

struct SentryMcp;

#[derive(Default, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
struct Settings {
    agent: bool,
}

impl Extension for SentryMcp {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        _: &ContextServerId,
        project: &Project,
    ) -> Result<Command> {
        let npx = if let Some(dir) = node_binary_path()?.strip_suffix("/node") {
            format!("{dir}/npx")
        } else {
            "npx".into()
        };

        let settings = ContextServerSettings::for_project("sentry-mcp", project)?
            .settings
            .and_then(|val| {
                serde_json::from_value(val)
                    .inspect_err(|e| eprintln!("parsing sentry-mcp settings failed: {e}"))
                    .ok()
            })
            .unwrap_or(Settings::default());

        let url = format!(
            "https://mcp.sentry.dev/mcp?agent={}",
            if settings.agent { "1" } else { "0" },
        );

        eprintln!("sentry-mcp url: {url}");

        Ok(Command {
            command: npx,
            args: vec!["-y".into(), "mcp-remote@latest".into(), url],
            env: env::vars().collect(),
        })
    }

    fn context_server_configuration(
        &mut self,
        _context_server_id: &ContextServerId,
        _project: &Project,
    ) -> Result<Option<ContextServerConfiguration>> {
        Ok(Some(ContextServerConfiguration {
            installation_instructions: include_str!("instructions.md").into(),
            default_settings: include_str!("default-settings.json5").into(),
            settings_schema: serde_json::to_string(&schema_for!(Settings)).unwrap(),
        }))
    }
}

register_extension!(SentryMcp);
