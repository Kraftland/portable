/*
	This module implements the Permission Store of Portable --expose switches.

	Permissions are stored as follows:
		Root
		|- table: top.kimiblock.Portable
		|--- id: expose-(rw, ro, device)
		|------ app: sandbox_id
		|--------- permissions: array of Strings (must be absolute paths!)
*/

/**
	Update the permission store with new permissions, overriding old ones without appending
*/
pub async fn update_stored_permissions(
	bus:	&zbus::Connection,
	app_id:	&str,
	rw:	&Vec<(std::path::PathBuf, std::path::PathBuf)>,
	ro:	&Vec<(std::path::PathBuf, std::path::PathBuf)>,
	device:	&Vec<(std::path::PathBuf, std::path::PathBuf)>,
) -> Result<(), zbus::Error> {
	let proxy = crate::ipc::portals::permission_store::PermissionStoreProxy::new(bus)
		.await
		?;

	// rw
	{
		let mut perms = vec![];

		for path in rw {
			perms.push(
				path
					.0
					.to_string_lossy()
					.to_string()
			);
		}

		proxy.set_permission(
			"top.kimiblock.Portable",
			true,
			"expose-rw",
			app_id,
			perms,
		)
			.await
			?
	};

	// ro
	{
		let mut perms = vec![];

		for path in ro {
			perms.push(
				path
					.0
					.to_string_lossy()
					.to_string()
			);
		}

		proxy.set_permission(
			"top.kimiblock.Portable",
			true,
			"expose-ro",
			app_id,
			perms,
		)
			.await
			?
	};

	// dev
	{
		let mut perms = vec![];

		for path in device {
			perms.push(
				path
					.0
					.to_string_lossy()
					.to_string()
			);
		}

		proxy.set_permission(
			"top.kimiblock.Portable",
			true,
			"expose-device",
			app_id,
			perms,
		)
			.await
			?
	};

	Ok(())
}
