mod bw_bind_par;
mod args;
pub mod share_file;
mod permission_reset;
pub mod open_home;
pub mod help;

pub use permission_reset::{reset, ResetError};

/**
	Parse the command line collection, it also handles some legacy environment variables.

	Actions are not performed here, instead they are handled in main thread.
*/
pub async fn parse(logger: crate::logger::LogSender) -> Result<super::options::RuntimeOpts, RuntimeOptsError> {
	let mut options = args::parse(
		logger.clone(),
	)
		.await
		.map_err(RuntimeOptsError::CmdlineError)
		?;

	if let Some(v) = bw_bind_par::get_bwbindpar_opts() {
		options.file_expose_intent.push(v);
	};

	Ok(options)
}

#[derive(thiserror::Error, Debug)]
pub enum RuntimeOptsError {
	#[error("Error parsing command line arguments: {0:#?}")]
	CmdlineError(args::CmdlineError)
}
