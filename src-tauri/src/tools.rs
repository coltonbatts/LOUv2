use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "tool", content = "args")]
pub enum ToolAction {
    ReadFile { path: String },
    SearchWorkspace { query: String },
    ExecuteCommand { command: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct ToolSchema {
    pub name: &'static str,
    pub description: &'static str,
    pub parameters: serde_json::Value,
}

pub struct ToolRegistry;

impl ToolRegistry {
    pub fn get_schemas() -> Vec<ToolSchema> {
        vec![
            ToolSchema {
                name: "read_file",
                description: "Read the contents of a file in the workspace.",
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "path": {
                            "type": "string",
                            "description": "The relative path to the file"
                        }
                    },
                    "required": ["path"]
                }),
            },
            ToolSchema {
                name: "search_workspace",
                description: "Search for a string across all files in the workspace.",
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "query": {
                            "type": "string",
                            "description": "The string query to search for"
                        }
                    },
                    "required": ["query"]
                }),
            },
            ToolSchema {
                name: "execute_command",
                description: "Execute a shell command in the workspace root.",
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "command": {
                            "type": "string",
                            "description": "The command to execute"
                        }
                    },
                    "required": ["command"]
                }),
            },
        ]
    }
}
