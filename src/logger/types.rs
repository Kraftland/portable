/**
	The ConsoleObject struct dictates how we do I/O on stdin/stdout/stderr

	Due to various reasons, the console may not be suitable to do Async I/O,
	that is, for instance, a plain file redirection.

	ConsoleObject methods should largely be zero-copy

	It is not meant to be manipulated from outside, instead caller should use published
	methods to interact with the abstracted console.
*/
pub struct ConsoleObject {
	/**
		A tokio broadcast channel for receiving input

		New keystrokes are recognised by all receivers.
	*/
	stdin_rx:	tokio::sync::broadcast::Receiver<std::sync::Arc<[u8]>>,

	/**
		A tokio mpsc channel for sending output to the standard output.
	*/
	stdout_tx:	tokio::sync::mpsc::UnboundedSender<std::sync::Arc<[u8]>>,

	/**
		A tokio mpsc channel for sending output to the standard error.
	*/
	stderr_tx:	tokio::sync::mpsc::UnboundedSender<std::sync::Arc<[u8]>>,
}

impl ConsoleObject {

	/**
		The new() function gives a new ConsoleObject, along with the following 3 channels:

		sender of standard input broadcast channel

		receiver of standard output mpsc channel

		receiver of standard error mpsc channel
	*/
	fn new()
		->
		(
			Self,
			tokio::sync::broadcast::Sender<std::sync::Arc<[u8]>>,
			tokio::sync::mpsc::UnboundedReceiver<std::sync::Arc<[u8]>>,
			tokio::sync::mpsc::UnboundedReceiver<std::sync::Arc<[u8]>>,
		)
	{
		let (stdin_tx, stdin_rx) = tokio::sync::broadcast::channel(16);

		let (stdout_tx, stdout_rx) = tokio::sync::mpsc::unbounded_channel();

		let (stderr_tx, stderr_rx) = tokio::sync::mpsc::unbounded_channel();

		(
			Self {
				stdin_rx,
				stdout_tx,
				stderr_tx,
			},

			stdin_tx,

			stdout_rx,

			stderr_rx,
		)
	}
}
