use louv2_lib::config::ConfigStore;
use louv2_lib::models::{LocalModelConfig, ModelManager};
use louv2_lib::types::OperatorMode;
use std::time::Instant;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("--- LOUv2 Evaluation Harness ---");

    let mut config = LocalModelConfig::liquidai_preset();
    config.timeout_ms = 30000;

    let mock_packet = r#"
[recent_file] App.tsx
import React from 'react';
function App() { return <div>Hello World</div>; }
export default App;

[scan_diff] Recent changes
Modified files: App.tsx
"#;

    run_eval("Answer Question mode", OperatorMode::AnswerQuestion, mock_packet, &config).await?;
    run_eval("Generate Tags mode", OperatorMode::GenerateTags, mock_packet, &config).await?;
    run_eval("Choose Tool Action mode", OperatorMode::ChooseToolAction, mock_packet, &config).await?;

    Ok(())
}

async fn run_eval(
    label: &str,
    mode: OperatorMode,
    packet: &str,
    config: &LocalModelConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("\n=== {} ===", label);
    
    // In a real harness, we'd mock the ConfigStore or bypass it.
    // Since ModelManager requires a ConfigStore, and it reads from disk,
    // let's just initialize it with a temp directory.
    let temp_dir = tempfile::tempdir()?;
    let config_store = ConfigStore::from_path(temp_dir.path().join("config.json"));
    config_store.save(config)?;

    let manager = ModelManager::new(config_store);
    
    let start = Instant::now();
    match manager.run_operator_packet(packet, mode).await {
        Ok(result) => {
            let duration = start.elapsed();
            println!("Time taken: {:?}", duration);
            println!("Response:\n{}", result.content);
        }
        Err(e) => {
            println!("Error: {}", e);
        }
    }

    Ok(())
}
