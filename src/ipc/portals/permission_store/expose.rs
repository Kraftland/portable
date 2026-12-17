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
	Updates the permission in PermissionStore. Currently it does not preserve previous permissions
*/
pub async fn update(
	sandbox_id:	&str,
	bus:		&zbus::Connection,
	rw:		Option<Vec<std::path::PathBuf>>,
	ro:		Option<Vec<std::path::PathBuf>>,
	device:		Option<Vec<std::path::PathBuf>>,
) -> zbus::Result<()> {
	let proxy = super::PermissionStoreProxy::new(&bus).await?;

	{
		let mut ret = vec![];

		for path in rw.unwrap_or(vec![]) {
			ret.push(
				path.to_string_lossy().to_string()
			);
		};

		proxy.set_permission(
			"top.kimiblock.Portable",
			true,
			"expose-rw",
			sandbox_id,
			ret,
		)
			.await
			?
	};
	{
		let mut ret = vec![];

		for path in ro.unwrap_or(vec![]) {
			ret.push(
				path.to_string_lossy().to_string()
			);
		};

		proxy.set_permission(
			"top.kimiblock.Portable",
			true,
			"expose-ro",
			sandbox_id,
			ret,
		)
			.await
			?
	};
	{
		let mut ret = vec![];

		for path in device.unwrap_or(vec![]) {
			ret.push(
				path.to_string_lossy().to_string()
			);
		};

		proxy.set_permission(
			"top.kimiblock.Portable",
			true,
			"expose-device",
			sandbox_id,
			ret,
		)
			.await
			?
	};

	Ok(())
}

/**
	Query a single expose permission entry. PermissionStore returns NotFound
	when the table/id has never been created for this sandbox; treat that as an
	empty permission list while still propagating other D-Bus errors.
*/
/**
	Normalize the PermissionStore lookup result. NotFound means the entry has
	never been created for this sandbox, which is equivalent to no saved
	permissions; other errors are real failures and must be propagated.
*/
fn normalize_permission_lookup(
	result:	Result<Vec<String>, zbus::Error>,
) -> Result<Vec<String>, zbus::Error> {
	match result {
		Err(zbus::Error::MethodError(name, _, _))
			if name.as_str() == "org.freedesktop.portal.Error.NotFound"
		=> Ok(vec![]),
		other	=> other,
	}
}

async fn get_permission(
	proxy:	&super::PermissionStoreProxy<'_>,
	id:	&str,
	sandbox_id:	&str,
) -> Result<Vec<String>, zbus::Error> {
	normalize_permission_lookup(
		proxy
			.get_permission("top.kimiblock.Portable", id, sandbox_id)
			.await
	)
}

/**
	Retrieve the permission types as PathBufs, in order of rw,ro,device.
*/
pub async fn get(
	sandbox_id:	&str,
	bus:		&zbus::Connection,
)
	-> Result<(Vec<std::path::PathBuf>, Vec<std::path::PathBuf>, Vec<std::path::PathBuf>), zbus::Error>
{

	let proxy = super::PermissionStoreProxy::new(bus)
		.await
		?;

	let rw = {
		let raw_rw_permissions = get_permission(&proxy, "expose-rw", sandbox_id)
			.await
			?;

		let mut ret = vec![];

		for perm in raw_rw_permissions {
			let path = std::path::PathBuf::from(perm);

			if ! path.is_absolute() {
				return Err(
					zbus::Error::Failure(
						format!("Expected an absolute path, found {path:?}")
					)
				);
			}

			ret.push(
				path
			);
		};
		ret
	};

	let ro = {
		let raw_rw_permissions = get_permission(&proxy, "expose-ro", sandbox_id)
			.await
			?;

		let mut ret = vec![];

		for perm in raw_rw_permissions {
			let path = std::path::PathBuf::from(perm);

			if ! path.is_absolute() {
				return Err(
					zbus::Error::Failure(
						format!("Expected an absolute path, found {path:?}")
					)
				);
			}

			ret.push(
				path
			);
		};
		ret
	};

	let device = {
		let raw_rw_permissions = get_permission(&proxy, "expose-device", sandbox_id)
			.await
			?;

		let mut ret = vec![];

		for perm in raw_rw_permissions {
			let path = std::path::PathBuf::from(perm);

			if ! path.is_absolute() {
				return Err(
					zbus::Error::Failure(
						format!("Expected an absolute path, found {path:?}")
					)
				);
			}

			ret.push(
				path
			);
		};
		ret
	};

	Ok(
		(
			rw,
			ro,
			device,
		)
	)


}

#[cfg(test)]
mod tests {
	use super::normalize_permission_lookup;

	fn method_error(name: &str) -> zbus::Error {
		zbus::Error::MethodError(
			zbus::names::OwnedErrorName::try_from(name.to_string())
				.expect("valid D-Bus error name"),
			None,
			zbus::Message::method_call(
				"/org/freedesktop/portal/PermissionStore",
				"GetPermission",
			)
				.expect("valid method call")
				.build(&())
				.expect("valid message body"),
		)
	}

	#[test]
	fn not_found_is_treated_as_empty_permissions() {
		let result = normalize_permission_lookup(
			Err(method_error("org.freedesktop.portal.Error.NotFound"))
		);

		assert_eq!(
			result.expect("NotFound should map to empty permissions"),
			Vec::<String>::new()
		);
	}

	#[test]
	fn other_method_errors_are_propagated() {
		let result = normalize_permission_lookup(
			Err(method_error("org.freedesktop.DBus.Error.AccessDenied"))
		);

		assert!(
			matches!(
				result,
				Err(zbus::Error::MethodError(name, _, _))
					if name.as_str() == "org.freedesktop.DBus.Error.AccessDenied"
			)
		);
	}

	#[test]
	fn existing_permissions_are_preserved() {
		let permissions = vec!["/home/xiaoyi/Downloads".to_string()];
		let result = normalize_permission_lookup(Ok(permissions.clone()));

		assert_eq!(
			result.expect("existing permissions should pass through"),
			permissions
		);
	}
}
