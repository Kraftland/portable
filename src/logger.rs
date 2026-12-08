mod config;

/**
	The console module handles actual I/O on the console. It maintains a thread to process
	incoming requests and broadcasts stdin.
*/
mod console;

/**
	Types defines the public ConsoleObject interface
*/
pub mod types;

#[cfg(test)]
mod test;

/**
	The messages module holds all possible logging messages.

	They are defined in four different categories: debug, info, warn, critical.

	The central LogMessage Enum holds aforementioned categories as enum variants, and those four
	then hold the actual message.

	Every variant must implement the std::fmt::Display trait.
*/
pub mod messages;

/**
	LoggingConfig designates the initial configuration for logging thread.

	It has a function get() implemented by config module.
*/
#[derive(Debug)]
pub enum LoggingConfig {
	Console {
		colour:	ColourVariant,
	},
	Plain {
		reason:	config::PlainReason,
	},
}

#[derive(Debug)]
pub enum ColourVariant {
	Normal,
	Special,
}

pub type LogSender = tokio::sync::mpsc::Sender<messages::LogMessage>;

pub async fn logger (
	mut log_rx:	tokio::sync::mpsc::Receiver<messages::LogMessage>,
	stop:		std::sync::Arc<crate::stop::Stop>,
)
{
	let logging_config = LoggingConfig::get();

	let (
		debug_fmt,

		info_fmt,
		warn_fmt,
		fatal_fmt,
	) = {
		match &logging_config {
			LoggingConfig::Plain { reason: _ }
						=> {
				(
					"[Debug]:",
					"[Info]:",
					"[Warn]:",
					"[Fatal]:",
				)
			}
			LoggingConfig::Console { colour }
						=> {
				match colour {
					ColourVariant::Normal	=> {
						(
							"\x1b[38;2;125;241;118m[Debug]\x1b[0m:",
							"\x1b[38;2;119;222;250m[Info]\x1b[0m:",
							"\x1b[38;2;255;209;59m[Warn]\x1b[0m:",
							"\x1b[38;2;255;0;0m[Fatal]\x1b[0m:",
						)
					}
					ColourVariant::Special	=> {
						(
							"\x1b[38;2;213;161;115m[Debug]\x1b[0m:",
							"\x1b[38;2;213;161;115m[Info]\x1b[0m:",
							"\x1b[38;2;213;161;115m[Warn]\x1b[0m:",
							"\x1b[38;2;255;0;0m[Fatal]\x1b[0m:",
						)
					}
				}
			}
		}
	};

	#[cfg(debug_assertions)]
	println!("{}\tUsing logger configuration: {:#?}", &debug_fmt, &logging_config);

	loop {
		let msg = tokio::select! {
			biased;
			msg	=	log_rx.recv()			=> {msg}
			_	=	stop.pre_parent.cancelled()	=> {
				log_rx.close();
				continue;
			}
		};

		let msg = match msg {
			Some(v)	=> {v}
			None	=> {return;}
		};

		log(
			msg,
			#[cfg(debug_assertions)]
			debug_fmt,
			info_fmt,
			warn_fmt,
			fatal_fmt,
		);
	}
}

/**
	Handle the actual logging stuff. Splitting would allow us to perform inlining
*/
#[inline]
fn log(
	msg:		messages::LogMessage,

	#[cfg(debug_assertions)]
	debug_fmt:	&str,

	info_fmt:	&str,

	warn_fmt:	&str,

	fatal_fmt:	&str,
) {
	match msg {
		#[cfg(debug_assertions)]
		messages::LogMessage::Debug(_)	=> {
			println!("{}\t{}", debug_fmt, msg);
		}
		messages::LogMessage::Info(_)	=> {
			println!("{}\t\t{}", info_fmt, msg);
		}
		messages::LogMessage::Warn(_)	=> {
			eprintln!("{}\t\t{}", warn_fmt, msg);
		}
		messages::LogMessage::Fatal(_)	=> {
			eprintln!("{}\t{}", fatal_fmt, msg);
		}
	};
}
