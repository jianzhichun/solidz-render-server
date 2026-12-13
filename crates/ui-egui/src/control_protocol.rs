//! What SolidCraft's control requests mean to the shared control server (`solidcraft_control`):
//! the one [`Protocol`] every host of this UI answers with, so a client bridged to any of them
//! (the desktop app, an embedding host's offscreen render server) sees the same app: the same
//! summaries and timeouts, the same document name, change event and revision method, and the
//! same capabilities. Moved here unchanged from the desktop app's `control_server.rs`.

use serde_json::{Value, json};
use solidcraft_control::server::{Protocol, Summary};
use solidcraft_engine::control_pending;

/// What SolidCraft's requests mean to the control server: commands by their ids, batches and
/// scripts by their steps, and which ones read, write a file or change the design.
pub struct AppProtocol;

impl Protocol for AppProtocol {
    fn summary(&self, method: &str, p: &Value) -> Summary {
        let command = match method {
            "engine.execute" | "command" => p.get("command").and_then(Value::as_str).and_then(solidcraft_engine::find_command).map(|c| c.id),
            _ => None,
        };
        let steps = match method {
            "engine.batch" | "engine.script" => p.get("commands").and_then(Value::as_array).map(Vec::len),
            _ => None,
        };
        Summary {
            what: control_pending::describe(method, p),
            effect: control_pending::effect(method, p),
            command,
            steps,
            long: method == "engine.batch" || method == "assistant.wait",
        }
    }

    fn document(&self) -> &'static str {
        "design"
    }

    fn change_event(&self) -> &'static str {
        "design.changed"
    }

    fn revision_method(&self) -> &'static str {
        "document.revision"
    }

    fn docs(&self) -> &'static str {
        "docs/control-protocol.md"
    }

    fn stop_on_disconnect(&self, method: &str) -> bool {
        method == "control.joint_drive" || method == "assistant.wait"
    }

    fn is_read_only(&self, method: &str, params: &Value) -> bool {
        match method {
            "document.revision" | "document.selection" | "mcp.options" => true,
            "engine.execute" | "command" => {
                params.get("command").or_else(|| params.get("id")).and_then(Value::as_str).is_some_and(|c| {
                    matches!(c, "document.list" | "document.revision" | "document.selection" | "engine.commands" | "engine.describe")
                })
            }
            "ui.documents" => params.get("action").is_none_or(|a| a.is_null() || a.as_str() == Some("list")),
            _ => false,
        }
    }

    /// Plugin package jobs and active/waiting/queued file-load operations (`file_load`) that may
    /// affect callers waiting on the desktop app.
    fn background(&self) -> Vec<Value> {
        let mut jobs = crate::plugin_install::running_jobs();
        jobs.extend(crate::file_load_running_summary());
        jobs
    }

    /// Advertise the app's version and extensions to the control protocol.
    fn capabilities(&self) -> Value {
        json!({
            "version": env!("CARGO_PKG_VERSION"),
            "param_check": solidcraft_engine::schema::ParamCheck::ALL.map(|l| l.name()),
            "plugin_tools": true,
            "screenshot_labels": ["bodies"],
            "joint_drive": true,
            "joint_pose": true,
            "assistant_bridge": true,
        })
    }
}
