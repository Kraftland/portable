/**
	This public function handles DISPLAY environment

	It passes the variable to the sandbox, and binds a socket under /tmp/.X11-unix
*/
pub async fn handle_display(
	logger:		&crate::logger::LogSender,
	env:		&crate::envs::holder::HoldChannel,
	bind_rule:	&mut Vec<crate::bind::types::BindRule>,
) -> Result<(), super::DisplayBindError> {
	/*
		See the Display Names section of
		https://xorg.freedesktop.org/archive/X11R7.5/doc/man/man7/X.7.html
	*/
	let (
		hostname,
		displaynumber,
		screennumber
	) = {
		let env = std::env::var("DISPLAY")
			.map_err(super::DisplayBindError::DisplayVarError)
			?;

		let (hostname, displaynum_and_screennum) = match env.split_once(":") {
			Some(v)	=> (v.0, v.1),
			None	=> {
				return Err(super::DisplayBindError::DisplayMissingComma);
			}
		};

		let (display_num, screen_num) = match displaynum_and_screennum.split_once(".") {
			Some(v)	=> {
				(
					v.0
						.parse::<i32>()
						.map_err(super::DisplayBindError::ParseDisplayi32)
						?,
					v.1
						.parse::<i32>()
						.map_err(super::DisplayBindError::ParseDisplayi32)
						?,
				)
			}
			None	=> {
				(
					displaynum_and_screennum
						.parse::<i32>()
						.map_err(super::DisplayBindError::ParseDisplayi32)
						?,
					0,
				)
			}
		};

		(
			hostname.trim().to_string(),
			display_num,
			screen_num,
		)
	};

	if ! hostname.is_empty() {
		let _ = logger.send(
			crate::logger::messages::LogMessage::Warn(
				crate::logger::messages::warn::WarnMessage::RemoteDisplay,
			),
		).await;
		return Ok(());
	};

	env.send(
		crate::envs::holder::EnvMessage::Add {
			key: "DISPLAY".into(),
			value: format!("{}:{}.{}", hostname.trim(), displaynumber, screennumber),
		}
	)
		.await
		.map_err(super::DisplayBindError::SendEnvError)
		?;

	/*
		The UDS for display number n is /tmp/.X11-unix/X{n}

		Documented under Files section in
		https://xorg.freedesktop.org/archive/X11R7.5/doc/man/man1/Xserver.1.html
	*/
	let display_socket = {
		let mut path = std::path::PathBuf::from("/tmp/.X11-unix/");

		path.push(
			format!("X{}", displaynumber)
		);

		path
	};

	match tokio::fs::try_exists(&display_socket).await {
		Ok(true)	=> {
			bind_rule.push(
				crate::bind::types::BindRule::Path {
					source:	display_socket.to_path_buf(),
					dest:	display_socket,
					class:	crate::bind::types::BindType::ReadWrite,
				}
			);
		}
		Ok(false)	=> {}
		Err(e)		=> {
			let _ = logger.send(
				crate::logger::messages::LogMessage::Warn(
					crate::logger::messages::warn::WarnMessage::DisplaySocketIO(e)
				)
			).await;
		}
	};



	Ok(())
}
