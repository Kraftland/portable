# CLI arguments

---

Environment variables:

- PORTABLE_CONF		-> Required
	- Possible values:
		- Application ID of installed sandbox under /usr/lib/portable/info (recommended), or XDG_CONFIG_DIR/portable/info
			- The configuration will be read from info/ID/config.toml
		- Relative or absolute path to a configuration file


Command line arguments (optional):

```
	--debug-shell	-	-> Enter the sandbox via a bash shell
	--opendir	-	-> Open the sandbox's home directory
	--share-files	-	-> Place files in sandbox's "Shared" directory
	--share-directory	-> Share a directory using the same way
	--quit	-	-	-> Terminate running sandbox
	--	-	-	-> Any argument after this double dash will be passed to the application. Command line arguments may be interpreted as absolute path and passed to the sandbox. See 02-file-forwarding.md.
	--expose <orig> <dest>	-> See further doc below
	--revoke-permissions	-> Revoke runtime application permissions, including Dynamic Permissions and File access
	-h | --help	-	-> Print a simple help
```


# Exposing files
The `--expose` flag bind host origin path to sandbox destination. Prefix `<dest>` with ro: to bind read-only, or dev: to bind device. This will not work if the sandbox has already started, but a special mechanism works this around:

Portable opens the host file and pass it into the sandbox as FDs. They will appear under `$XDG_RUNTIME_DIR/doc/<random string>/` with their original name. Portable automatically rewrites the application command line to use those paths, so text editors and other applications can operate smoothly.