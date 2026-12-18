mod content;
mod write;

#[derive(thiserror::Error, Debug)]
pub enum FlatpakInfoError {
	#[error("I/O error creating file: {0:#?}")]
	CreateError(std::io::Error),

	#[error("I/O error writing file: {0:#?}")]
	WriteError(std::io::Error),

	#[error("Could not obtain a shared lock on .ref: {}", 0.1)]
	LockError((std::fs::File, nix::errno::Errno)),
}

/**
	Create the flatpak-info file
*/
pub async fn create(
	config:			std::sync::Arc<crate::config::Config>,
	instance_id:		std::sync::Arc<String>,
	xdg:			std::sync::Arc<crate::xdg::XdgDirs>,

	portable_runtime:	std::sync::Arc<crate::bind::subsystems::dirs::portable_runtime::PortableRuntime>,

	#[cfg(feature = "flatpak")]
	flatpak_runtime:	std::sync::Arc<crate::bind::subsystems::dirs::flatpak::FlatpakRuntime>,
) -> Result<std::path::PathBuf, FlatpakInfoError> {
	write::write(
		content::generate(&config, instance_id, xdg).await,
		portable_runtime,

		#[cfg(feature = "flatpak")]
		flatpak_runtime,
		#[cfg(feature = "flatpak")]
		&config.metadata.sandbox_id,
	).await
}
