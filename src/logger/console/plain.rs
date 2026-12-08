/**
	Plain mode does not have any input to broadcast.

	Just hold the sender.
*/
pub async fn plain_stdin(
	_stdin_tx:		tokio::sync::broadcast::Sender<std::sync::Arc<[u8]>>,
	stop:			std::sync::Arc<crate::stop::Stop>,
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
