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
	stdout_tx:	tokio::sync::mpsc::Sender<std::sync::Arc<[u8]>>,

	/**
		A tokio mpsc channel for sending output to the standard error.
	*/
	stderr_tx:	tokio::sync::mpsc::Sender<std::sync::Arc<[u8]>>,
}
