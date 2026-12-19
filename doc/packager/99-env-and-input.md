# Environment Variables

Environment variables are sourced from `XDG_DATA_HOME/stateDirectory/portable.env`.

It is worth noting that setting environment variable for portable doesn't work for the underlying application sandbox. That of the environment should be set in a global manner, i.e. at least for the user service manager.

Some environments, listed below, will have special effects for portable or the sandbox environment:

- XMODIFIERS
	- Controls the Input Method detection of Portable when X11 compatibility is enabled, which controls `QT_IM_MODULE` in the sandbox.
- bwBindPar
	- Bind a specified directory into sandbox. Notice that it requires user consent and is deprecated. See General/01-cli-arguments.md about the new `--expose` switch.

# Input Method
Portable automatically determines which environment variable are required for the user, based on the aforementioned `XMODIFIERS` variable.

It currently supports Fcitx5 and iBus, with experimental support for SCIM.