# File Forwarding

Portable has a logic to forward files specified in command line options. This allows text editors to open files directly via the system file manager.

This behaviour is controlled via `privacy.file_forwarding`. When enabled, Portable parses application command line arguments for absolute file paths and pass it into the sandbox using XDG Document Portal.

An argument will be designated as suitable for forwarding if:

1. It is an absolute path
2. It is not a directory
3. The user allows relevant Dynamic Permission for this operation

After a path is determined as eligible, it is passed in form of a open file descriptor into the sandbox and stored under a location `$XDG_RUNTIME_DIR/doc/$ID/$(basename $FILE)`. Though there is no need to care about this technical detail because Portable stores a mapping of the outside host path and this sandbox path. When the sandbox starts a new executable, arguments will be automatically replaced to reflect the sandbox path, enabling for a seamless and compatible experience for opening files via CLI and File Managers.