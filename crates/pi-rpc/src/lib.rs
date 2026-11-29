use anyhow::{Context, Result};
use serde_json::{json, Value};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::{Child, ChildStdin, Command},
    sync::mpsc,
};
use uuid::Uuid;

/// Minimal Pi RPC process wrapper.
///
/// Pi RPC communicates with newline-delimited JSON. This client forwards
/// parsed events; a higher layer must interpret the protocol's event types.
/// Keep agent tools restricted: student code execution is a separate concern.
pub struct PiRpcClient {
    child: Child,
    stdin: ChildStdin,
    events: mpsc::UnboundedReceiver<Value>,
}

impl PiRpcClient {
    /// Launch Pi in RPC mode with a selected provider and model.
    pub async fn spawn(provider: &str, model: &str) -> Result<Self> {
        let mut child = Command::new("pi")
            .arg("--mode")
            .arg("rpc")
            .arg("--no-session")
            .arg("--provider")
            .arg(provider)
            .arg("--model")
            .arg(model)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::inherit())
            .kill_on_drop(true)
            .spawn()
            .context("failed to start Pi; verify `pi` is installed and on PATH")?;

        let stdin = child.stdin.take().context("Pi stdin was not available")?;
        let stdout = child.stdout.take().context("Pi stdout was not available")?;
        let (tx, events) = mpsc::unbounded_channel();

        tokio::spawn(async move {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();

            loop {
                line.clear();
                match reader.read_line(&mut line).await {
                    Ok(0) => break,
                    Ok(_) => {
                        let record = line
                            .strip_suffix('\n')
                            .unwrap_or(&line)
                            .strip_suffix('\r')
                            .unwrap_or(line.as_str());
                        if record.is_empty() {
                            continue;
                        }

                        let event = match serde_json::from_str::<Value>(record) {
                            Ok(event) => event,
                            Err(error) => json!({
                                "type": "client_parse_error",
                                "message": error.to_string()
                            }),
                        };
                        if tx.send(event).is_err() {
                            break;
                        }
                    }
                    Err(error) => {
                        let _ = tx.send(json!({
                            "type": "client_io_error",
                            "message": error.to_string()
                        }));
                        break;
                    }
                }
            }
        });

        Ok(Self { child, stdin, events })
    }

    /// Submit a prompt and return its client-generated correlation ID.
    ///
    /// A successful RPC response only confirms that Pi accepted the command;
    /// consume events until `agent_settled` to observe completion.
    pub async fn prompt(&mut self, message: &str) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        let command = json!({
            "id": id,
            "type": "prompt",
            "message": message
        });

        let mut bytes = serde_json::to_vec(&command)?;
        bytes.push(b'\n');
        self.stdin.write_all(&bytes).await?;
        self.stdin.flush().await?;
        Ok(id)
    }

    pub async fn next_event(&mut self) -> Option<Value> {
        self.events.recv().await
    }

    /// Close stdin so Pi can shut down cleanly after any active work completes.
    pub async fn shutdown(mut self) -> Result<()> {
        self.stdin.shutdown().await.context("failed to close Pi stdin")?;
        self.child.wait().await.context("failed while waiting for Pi")?;
        Ok(())
    }
}
