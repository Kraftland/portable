/**
	Plain mode does not have any input to broadcast.

	Just hold the sender.
*/
pub async fn plain_stdin(
	_stdin_tx:		tokio::sync::broadcast::Sender<std::sync::Arc<[u8]>>,
) {
	loop {
		tokio::time::sleep(std::time::Duration::MAX).await
	}
}
