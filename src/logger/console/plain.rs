/**
	Plain mode does not have any input to broadcast.

	Just hold the sender.
*/
pub async fn plain_stdin(
	_stdin_tx:		tokio::sync::broadcast::Sender<std::sync::Arc<[u8]>>,
) {
}

pub async fn plain_stdout(
	mut stdout_rx:		tokio::sync::mpsc::UnboundedReceiver<std::sync::Arc<[u8]>>,
) {
	let mut stdout = std::io::stdout();

	use std::io::Write;

	while let Some(v) = stdout_rx.recv().await {
		if let Err(e) = stdout
			.write_all(
				v
					.as_ref()
			)
		{
			eprintln!("Could not write to standard output: {}", e);
		};
	}
}

pub async fn plain_stderr(
	mut stderr_rx:		tokio::sync::mpsc::UnboundedReceiver<std::sync::Arc<[u8]>>,
) {
	let mut stderr = std::io::stderr();

	use std::io::Write;

	while let Some(v) = stderr_rx.recv().await {
		if let Err(e) = stderr
			.write_all(
				v
					.as_ref()
			)
		{
			eprintln!("Could not write to standard error: {}", e);
		};
	}
}
