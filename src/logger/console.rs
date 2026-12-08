/**
	Driver for the plain mode
*/
mod plain;

/**
	The public function run() operates the console depending on the provided mode.
*/
pub async fn run(
	console_config:		super::LoggingConfig,

	/*
		Grabbed from types::ConsoleObject::new()
	*/
	stdin_tx:		tokio::sync::broadcast::Sender<std::sync::Arc<[u8]>>,
	/*
		Grabbed from types::ConsoleObject::new()
	*/
	stdout_rx:		tokio::sync::mpsc::UnboundedReceiver<std::sync::Arc<[u8]>>,
	/*
		Grabbed from types::ConsoleObject::new()
	*/
	stderr_rx:		tokio::sync::mpsc::UnboundedReceiver<std::sync::Arc<[u8]>>,
) {
	match console_config {
		super::LoggingConfig::Plain { reason }			=> {

		}
		super::LoggingConfig::Console { colour: colour }	=> {}
	}
}
