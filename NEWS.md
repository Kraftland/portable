# Dev
## Notable Improvements
- Reduced the number of worker threads for the Init to make startup faster
- Make Init as PID 1 in sandbox to terminate sandbox without cgroup and systemd

# 21.1.1
## Notable Improvements
- Fixed a bug causing crashes on untranslated locales

## Internal Changes
### Daemon
* typo fix by @Kimiblock in https://github.com/Kraftland/portable/pull/1470
* locale: update all supported locales by @Kimiblock in https://github.com/Kraftland/portable/pull/1472
* main: tolerate gettext init error by @Kimiblock in https://github.com/Kraftland/portable/pull/1473
* init more locales by @Kimiblock in https://github.com/Kraftland/portable/pull/1474

# 21.1

## Notable Improvements
- Fixed Xwayland and X.Org servers crashing when compiling keymap
- Worked around an XDG Desktop Portals change that checks for shared locks of .ref
- Reworked X11 display management to decode DISPLAY and bind the individual socket

## Internal Changes
### Daemon
* backport Init fix by @Kimiblock in https://github.com/Kraftland/portable/pull/1462
* unbrick background apps by @Kimiblock in https://github.com/Kraftland/portable/pull/1466
* Rework X11 display management by @Kimiblock in https://github.com/Kraftland/portable/pull/1467
* update envs docs by @Kimiblock in https://github.com/Kraftland/portable/pull/1468
### Init
* seccomp: put setuid group to allowed list by @Kimiblock in https://github.com/Kraftland/portable-init/pull/96

# 21.0.1

## Notable Improvements
- Removed a redundant D-Bus lookup to make startup faster
- Reworked the expose subsystem to fix persistent permissions
- Fixed an issue where Portable may fail on empty expose permission table

## Internal Changes

### Daemon

* expose: warn instead of error on retrieve error by @Kimiblock in https://github.com/Kraftland/portable/pull/1457
* user subsystem: stop using debug formatting by @Kimiblock in https://github.com/Kraftland/portable/pull/1458
* only validate expose when enabled & fix expose question by @Kimiblock in https://github.com/Kraftland/portable/pull/1459
* rework the expose subsystem by @Kimiblock in https://github.com/Kraftland/portable/pull/1460

# 21.0: Opuntia

Next generation of sandbox is nigh.

Release 21.0 brings localised User Interface to Portable. An all-new Dynamic Permission system further advances into a zero-trust nature, while being even more user friendly. It also brings improved performance, bug fixes, isolated system directory and enhanced console streaming.

The Dynamic Permissions feature allows packagers to define every permission beforehand and let the user to _authorise_. It enables precise adjustments to static permissions. Allowing the user to use a sandboxed application without pre-defined permissions. It is essentially a layer of filter on the configuration. The persistent nature reduces interruption to the smallest extent, while also detecting a change in permissions for the user to audit. Important permissions are selected by default, but the user has freedom to disable any of them. It is integrated into the Inter Process Communications system of Portable, and resets when the user invoke `--revoke-permissions` on the application.

We believe in a secure and private future. This belief drives a continuing development of the Portable Sandbox.

## Notable Improvements
- `--expose` will not ask for permission again if approved previously
- Further hardened /sys access using landlock
- Init now notifies systemd when shutting down
- PID 1 now fails loudly when something horribly happens
- It is now not possible for application to overwrite certain control group interfaces
- Portable now requires user consent to use static permissions, see blog post for more detail: https://blog.kimiblock.top/2026/09/30/dynamic-versus-static/
- The Display Name property has been removed in Portable 22. Portable now retrieves localised `Name` property in applications' desktop file
- When running inside a console, window title will be dynamically updated to prevent mis-identification between sandboxes.
- Offloaded formatting to a dedicated logging thread. Portable starts up faster.
- Rewritten the GPU subsystem to make it more efficient
- Removed several duplicated systemd properties to speed up their startup
- thread-safe libudev is not required anymore
- Portable now terminates correctly when receiving a SIGTERM or SIGINT signal
- Fixed invalid symbolic links under /sys/class/drm
- Denied system calls would no longer spam journal
- Removed unotify from Init to gain higher performance under load and stop journal spam introduced by problematic applications. For debugging purposes, please use `ausearch -m SECCOMP -i` instead.
- The `/etc` directory is now isolated from the system
- Portable is now internationalised. Some UI elements may've already been translated to your locale, while others are in progress
- A transparent file passthrough experience has come. File forwarding is now a capability gated behind user consent and option `privacy.file_forwarding`. When enabled and allowed, it allows for a distraction-free experience of file passthrough
- Applications no longer emit "Authorization required, but no authorization protocol specified" and `vulkaninfo` will not coredump when X11 is disabled
- Fixed a bug causing Portable to exit when processing large chunks of console output
- Improved performance of console streaming
- Fixed a bug where console can remain silent after forwarding
- Fixed a bug where console may output corrupted data

## Internal Changes

### Daemon
* systemd: implement other ActiveState s by @Kimiblock in https://github.com/Kraftland/portable/pull/1318
* permission_store: implement the set_permission method by @Kimiblock in https://github.com/Kraftland/portable/pull/1319
* permission store: implement the get permission method by @Kimiblock in https://github.com/Kraftland/portable/pull/1320
* permission store: implement the get() function for expose by @Kimiblock in https://github.com/Kraftland/portable/pull/1321
* permission store: don't return error on non-existent permission by @Kimiblock in https://github.com/Kraftland/portable/pull/1322
* permission store: implement update for expose by @Kimiblock in https://github.com/Kraftland/portable/pull/1323
* user subsystem: implement permission matching by @Kimiblock in https://github.com/Kraftland/portable/pull/1324
* user subsystem: implement validate_stored_permission for expose module by @Kimiblock in https://github.com/Kraftland/portable/pull/1325
* expose: use the PermissionStore system by @Kimiblock in https://github.com/Kraftland/portable/pull/1326
* update NEWS by @Kimiblock in https://github.com/Kraftland/portable/pull/1329
* workflow: fix typo in a step by @Kimiblock in https://github.com/Kraftland/portable/pull/1330
* update Init by @Kimiblock in https://github.com/Kraftland/portable/pull/1332
* update Init by @Kimiblock in https://github.com/Kraftland/portable/pull/1333
* fix DualSense in Lockdown mode by @Kimiblock in https://github.com/Kraftland/portable/pull/1337
* workflows: update hostOS by @Kimiblock in https://github.com/Kraftland/portable/pull/1339
* Epic: strip out the Config module and implement permission storage by @Kimiblock in https://github.com/Kraftland/portable/pull/1334
* stop: remove redundant fields by @Kimiblock in https://github.com/Kraftland/portable/pull/1340
* general fixes by @Kimiblock in https://github.com/Kraftland/portable/pull/1341
* add clippy workflow by @Kimiblock in https://github.com/Kraftland/portable/pull/1342
* clippy: update hostOS by @Kimiblock in https://github.com/Kraftland/portable/pull/1343
* main: run consent checker after primary instance confirmation by @Kimiblock in https://github.com/Kraftland/portable/pull/1344
* main: remove useless format calls by @Kimiblock in https://github.com/Kraftland/portable/pull/1345
* xdg: remove redundant fields for struct init by @Kimiblock in https://github.com/Kraftland/portable/pull/1346
* session proxy: remove redundant fields by @Kimiblock in https://github.com/Kraftland/portable/pull/1347
* reset: tolerate errors during resets, as long as the proxy is set up by @Kimiblock in https://github.com/Kraftland/portable/pull/1348
* zenity backend: filter empty output by @Kimiblock in https://github.com/Kraftland/portable/pull/1349
* zenity backend: collect the return value as HashSet for faster lookup by @Kimiblock in https://github.com/Kraftland/portable/pull/1350
* next: bump version by @Kimiblock in https://github.com/Kraftland/portable/pull/1351
* bind: make ToCmdline and DeDupRules inline by @Kimiblock in https://github.com/Kraftland/portable/pull/1352
* systemd: notify with Stopping state when shutting down by @Kimiblock in https://github.com/Kraftland/portable/pull/1353
* drop friendly name from configuration by @Kimiblock in https://github.com/Kraftland/portable/pull/1354
* main: use to_path_buf to avoid cloning PathBuf by @Kimiblock in https://github.com/Kraftland/portable/pull/1355
* make dynamic permissions querying work without the desktop-file feature by @Kimiblock in https://github.com/Kraftland/portable/pull/1356
* main: replace .clone() with to_string() by @Kimiblock in https://github.com/Kraftland/portable/pull/1362
* add profiling builder by @Kimiblock in https://github.com/Kraftland/portable/pull/1363
* spawn: use `to_path_buf` for instance id by @Kimiblock in https://github.com/Kraftland/portable/pull/1364
* src/spawn: don't use blocking spawn manually by @Kimiblock in https://github.com/Kraftland/portable/pull/1365
* instance id: drop useless spawning by @Kimiblock in https://github.com/Kraftland/portable/pull/1366
* config: drop some outdated error handline technique by @Kimiblock in https://github.com/Kraftland/portable/pull/1367
* input: drop spawn_blocking wrapper by @Kimiblock in https://github.com/Kraftland/portable/pull/1368
* workflow: simplify daemon building by @Kimiblock in https://github.com/Kraftland/portable/pull/1370
* wayland: port to tokio try_exists, and avoid cloning for performance by @Kimiblock in https://github.com/Kraftland/portable/pull/1373
* x11: use tokio's try_exist, avoid cloning PathBuf and clear up unneeded alloc by @Kimiblock in https://github.com/Kraftland/portable/pull/1374
* update docs by @Kimiblock in https://github.com/Kraftland/portable/pull/1375
* ipc & subsystems: enforce no profile loading for bash as debug shell by @Kimiblock in https://github.com/Kraftland/portable/pull/1376
* workflow: simplify daemon clippy by @Kimiblock in https://github.com/Kraftland/portable/pull/1372
* workflow: simplify daemon debug build by @Kimiblock in https://github.com/Kraftland/portable/pull/1371
* workflow: simplify init building by @Kimiblock in https://github.com/Kraftland/portable/pull/1369
* start_transient: fix usage of a legacy numeric constant by @Kimiblock in https://github.com/Kraftland/portable/pull/1361
* remove useless format! in main by @Kimiblock in https://github.com/Kraftland/portable/pull/1360
* rules: use From instead of Into by @Kimiblock in https://github.com/Kraftland/portable/pull/1357
* remove redundant field names in struct initialization by @Kimiblock in https://github.com/Kraftland/portable/pull/1359
* set the application ID in terminal header and forbid overriding by @Kimiblock in https://github.com/Kraftland/portable/pull/1377
* ground work for next generation logging by @Kimiblock in https://github.com/Kraftland/portable/pull/1378
* bump submodule Init by @Kimiblock in https://github.com/Kraftland/portable/pull/1379
* add new definitions for logging messages by @Kimiblock in https://github.com/Kraftland/portable/pull/1380
* remove unused doc comment by @Kimiblock in https://github.com/Kraftland/portable/pull/1358
* Epic: next generation logging by @Kimiblock in https://github.com/Kraftland/portable/pull/1382
* update benchmarking tools by @Kimiblock in https://github.com/Kraftland/portable/pull/1383
* move exit logic to main(), avoid terminating early by @Kimiblock in https://github.com/Kraftland/portable/pull/1384
* move logger inline and fix oversight about channel closing by @Kimiblock in https://github.com/Kraftland/portable/pull/1385
* logger: use biased select by @Kimiblock in https://github.com/Kraftland/portable/pull/1386
* actually close the log receiver on cancellation token by @Kimiblock in https://github.com/Kraftland/portable/pull/1387
* stream: abort the resize thread on finish by @Kimiblock in https://github.com/Kraftland/portable/pull/1388
* stream: avoid cycling when SIGWINCH fails by @Kimiblock in https://github.com/Kraftland/portable/pull/1389
* fixup: input thread blocks shutdown by @Kimiblock in https://github.com/Kraftland/portable/pull/1390
* main: remove uneeded Ok statement by @Kimiblock in https://github.com/Kraftland/portable/pull/1392
* fixup: console stdin stream disconnect by @Kimiblock in https://github.com/Kraftland/portable/pull/1393
* stream: log when input thread crashes by @Kimiblock in https://github.com/Kraftland/portable/pull/1394
* desktop file: use push() for new lines by @Kimiblock in https://github.com/Kraftland/portable/pull/1395
* Fix a typo in WarnMessage by @Kimiblock in https://github.com/Kraftland/portable/pull/1396
* config: don't use match for true/false checks by @Kimiblock in https://github.com/Kraftland/portable/pull/1397
* systemd: start_transient: use DIsplay rather than Debug by @Kimiblock in https://github.com/Kraftland/portable/pull/1399
* rework GPU management by @Kimiblock in https://github.com/Kraftland/portable/pull/1398
* systemd: remove duplicated sandboxing rules by @Kimiblock in https://github.com/Kraftland/portable/pull/1400
* package: drop gputest by @Kimiblock in https://github.com/Kraftland/portable/pull/1401
* Handle signals correctly by @Kimiblock in https://github.com/Kraftland/portable/pull/1402
* gpu: make convert failable by @Kimiblock in https://github.com/Kraftland/portable/pull/1405
* fixup: /sys/class/drm have messed up symbolic links by @Kimiblock in https://github.com/Kraftland/portable/pull/1406
* bump Init by @Kimiblock in https://github.com/Kraftland/portable/pull/1408
* bump init by @Kimiblock in https://github.com/Kraftland/portable/pull/1409
* Rework /etc management by @Kimiblock in https://github.com/Kraftland/portable/pull/1410
* start_transient: disable unused IPAccounting by @Kimiblock in https://github.com/Kraftland/portable/pull/1411
* config: only pass logger on debug profile by @Kimiblock in https://github.com/Kraftland/portable/pull/1412
* start_transient: don't call subscribe() by @Kimiblock in https://github.com/Kraftland/portable/pull/1413
* start_transient: remove MemoryPressureWatch by @Kimiblock in https://github.com/Kraftland/portable/pull/1414
* mask: optimise for speed by @Kimiblock in https://github.com/Kraftland/portable/pull/1415
* epic: Document Portal renovations by @Kimiblock in https://github.com/Kraftland/portable/pull/1416
* etc: timezone should be localtime by @Kimiblock in https://github.com/Kraftland/portable/pull/1417
* attempt to make config translated by @Kimiblock in https://github.com/Kraftland/portable/pull/1418
* stream: use AsyncFd::register to replace deprecated new(), ensure safety of underlying FD by @Kimiblock in https://github.com/Kraftland/portable/pull/1419
* install the locale during package by @Kimiblock in https://github.com/Kraftland/portable/pull/1420
* zenity: check for zenity errors by @Kimiblock in https://github.com/Kraftland/portable/pull/1421
* provide infrastructure for i18n as org.kraftland.portable by @Kimiblock in https://github.com/Kraftland/portable/pull/1423
* remove stale C code by @Kimiblock in https://github.com/Kraftland/portable/pull/1424
* main: initialise i18n by @Kimiblock in https://github.com/Kraftland/portable/pull/1425
* system subsystem: use list_exists to batch path exist lookup by @Kimiblock in https://github.com/Kraftland/portable/pull/1426
* drop uclamp by @Kimiblock in https://github.com/Kraftland/portable/pull/1427
* renovate the mask and system subsystem by @Kimiblock in https://github.com/Kraftland/portable/pull/1428
* make Dynamic Permissions dialogue translatable by @Kimiblock in https://github.com/Kraftland/portable/pull/1429
* 简化简体翻译 by @sf467 in https://github.com/Kraftland/portable/pull/1430
* update docs by @Kimiblock in https://github.com/Kraftland/portable/pull/1431
* include a built-in --help menu by @Kimiblock in https://github.com/Kraftland/portable/pull/1432
* 试着优化一下翻译 by @sf467 in https://github.com/Kraftland/portable/pull/1434
* make update notif translatable by @Kimiblock in https://github.com/Kraftland/portable/pull/1433
* backport init changes by @Kimiblock in https://github.com/Kraftland/portable/pull/1435
* fix old ref in example config by @Kimiblock in https://github.com/Kraftland/portable/pull/1436
* File forwarding as a capability by @Kimiblock in https://github.com/Kraftland/portable/pull/1437
* implement display unbind to remove inherited variables by @Kimiblock in https://github.com/Kraftland/portable/pull/1438
* update docs by @Kimiblock in https://github.com/Kraftland/portable/pull/1439
* cmdline: use if let instead of matching by @Kimiblock in https://github.com/Kraftland/portable/pull/1440
* consent: remove redundant reference by @Kimiblock in https://github.com/Kraftland/portable/pull/1441
* small fixup by @Kimiblock in https://github.com/Kraftland/portable/pull/1442
* debug test: use reusable workflow by @Kimiblock in https://github.com/Kraftland/portable/pull/1443
* make stream async by @Kimiblock in https://github.com/Kraftland/portable/pull/1445
* stream: open fd 0 w/ O_NONBLOCK by @Kimiblock in https://github.com/Kraftland/portable/pull/1447
* logger: remove PlainReason by @Kimiblock in https://github.com/Kraftland/portable/pull/1448
* update news by @Kimiblock in https://github.com/Kraftland/portable/pull/1449
* stream: port stream_out to separate async fd by @Kimiblock in https://github.com/Kraftland/portable/pull/1450
* stream: don't call fcntl to add O_NONBLOCK on std::io::Stdin by @Kimiblock in https://github.com/Kraftland/portable/pull/1451
* stream: work on existing fd instead of cloning by @Kimiblock in https://github.com/Kraftland/portable/pull/1452
* desktop_file: remove extra conversion by @Kimiblock in https://github.com/Kraftland/portable/pull/1453

### Init
* add infrastructure to get host PID by @Kimiblock in https://github.com/Kraftland/portable-init/pull/79
* Implement MainPID updating by @Kimiblock in https://github.com/Kraftland/portable-init/pull/80
* systemd: restrict notify access to helper by @Kimiblock in https://github.com/Kraftland/portable-init/pull/81
* main: don't panic on IPC shutdown failure by @Kimiblock in https://github.com/Kraftland/portable-init/pull/82
* helper: terminate with SIGABRT when logging with fatal level by @Kimiblock in https://github.com/Kraftland/portable-init/pull/83
* landlock: further harden /sys to disallow writes towards certain core… by @Kimiblock in https://github.com/Kraftland/portable-init/pull/84
* improve startup performance by @Kimiblock in https://github.com/Kraftland/portable-init/pull/86
* unbrick DualSense in Lockdown by @Kimiblock in https://github.com/Kraftland/portable-init/pull/87
* systemd: notify with Stopping state when shutting down by @Kimiblock in https://github.com/Kraftland/portable-init/pull/88
* bump init version by @Kimiblock in https://github.com/Kraftland/portable-init/pull/89
* seccomp: respond with ERRNO 1 directly for deny filter by @Kimiblock in https://github.com/Kraftland/portable-init/pull/90
* filter: don't nitpick and use match by @Kimiblock in https://github.com/Kraftland/portable-init/pull/91
* remove unotify and use Errno instead by @Kimiblock in https://github.com/Kraftland/portable-init/pull/92
* drop uclamp support by @Kimiblock in https://github.com/Kraftland/portable-init/pull/93
* filter: set logging to true for debugging by @Kimiblock in https://github.com/Kraftland/portable-init/pull/94
* seccomp: generate binary optimised filter to improve performance for … by @Kimiblock in https://github.com/Kraftland/portable-init/pull/95

# 20.2

## Notable Improvements
- The MainPID property will now be set to Init, and sandboxed processes will no longer be able to update systemd unit status
- Init will not crash if shutdown request fails
- The `--revoke-permissions` switch will now handle ScreenShot, Location and Notifications permission
- Worked around an NVIDIA bug causing some GLX applications (Steam's login UI, for example) failing to create a dri3 screen, resulting in bad performance

## Internal Changes
* xcursor: support the CURSOR_SIZE property by @Kimiblock in https://github.com/Kraftland/portable/pull/1295
* forward: add XCURSOR_* to the list by @Kimiblock in https://github.com/Kraftland/portable/pull/1296
* update main process for systemd by @Kimiblock in https://github.com/Kraftland/portable/pull/1298
* ibus: allow receiving InputContext updates by @Kimiblock in https://github.com/Kraftland/portable/pull/1299
* ipc: implement the PermissionStore.list method by @Kimiblock in https://github.com/Kraftland/portable/pull/1300
* permission store: disable blocking APIs by @Kimiblock in https://github.com/Kraftland/portable/pull/1301
* permission store: define Permission Type for ScreenShot by @Kimiblock in https://github.com/Kraftland/portable/pull/1302
* permission store: implement the location permission by @Kimiblock in https://github.com/Kraftland/portable/pull/1303
* update Init by @Kimiblock in https://github.com/Kraftland/portable/pull/1304
* permission store: implement the notifications permission by @Kimiblock in https://github.com/Kraftland/portable/pull/1305
* permission store: implement reset by @Kimiblock in https://github.com/Kraftland/portable/pull/1306
* feat: support permission revoke for Location, ScreenShot and Notifications by @Kimiblock in https://github.com/Kraftland/portable/pull/1307
* session: allow pinging the iBus Portal (but not GetXXX) by @Kimiblock in https://github.com/Kraftland/portable/pull/1308
* session: allow introspecting the desktop portal by @Kimiblock in https://github.com/Kraftland/portable/pull/1309
* Warn about Packer compat by @Kimiblock in https://github.com/Kraftland/portable/pull/1310
* gpu: warn about deprecated boot_vga property by @Kimiblock in https://github.com/Kraftland/portable/pull/1311
* hybrid: re-allow GLX envs to be passed by @Kimiblock in https://github.com/Kraftland/portable/pull/1315
* x11: be clear about authority failures by @Kimiblock in https://github.com/Kraftland/portable/pull/1316

# 20.1

## Notable Improvements
- Chromium-based application will now work with full lockdown hardening with their internal sandbox.
- Fixed a bug causing Portable to not recognise `wp_security_context_manager_v1` on KWin and Niri
- XCURSOR_THEME is now set accordingly for legacy applications not utilising the cursor shape protocol
- Fixed warnings regarding empty lines in `portable.env`

## Internal Changes
### Daemon
* bus: guard debug logging behind debug build by @Kimiblock in https://github.com/Kraftland/portable/pull/1280
* portals: support the read_one method in Settings Portal by @Kimiblock in https://github.com/Kraftland/portable/pull/1281
* user subsystem: try to set the XCURSOR environment variable by @Kimiblock in https://github.com/Kraftland/portable/pull/1282
* update docs by @Kimiblock in https://github.com/Kraftland/portable/pull/1283
* init: update by @Kimiblock in https://github.com/Kraftland/portable/pull/1284
* subsystems: generate stub .desktop file by @Kimiblock in https://github.com/Kraftland/portable/pull/1285
* bump init by @Kimiblock in https://github.com/Kraftland/portable/pull/1286
* update readme by @Kimiblock in https://github.com/Kraftland/portable/pull/1287
* session bus: sandbox the iBus portal to prohibit Peer calls by @Kimiblock in https://github.com/Kraftland/portable/pull/1289
* fix job termination on KDE Plasma by @Kimiblock in https://github.com/Kraftland/portable/pull/1290
* session bus: further sandbox the Fcitx portal by @Kimiblock in https://github.com/Kraftland/portable/pull/1288
* display subsystem: simplify Wayland security context by @Kimiblock in https://github.com/Kraftland/portable/pull/1291
* get_address_with_sandbox: guard bus parent behind debug logging in https://github.com/Kraftland/portable/pull/1293
* user envs: a few fixes in https://github.com/Kraftland/portable/pull/1294

### Init
* seccomp: allow capset by @Kimiblock in https://github.com/Kraftland/portable-init/pull/76
* Reapply "inhibit: inhibit idle rather than suspend" by @Kimiblock in https://github.com/Kraftland/portable-init/pull/77
* don't intercept chroot calls by @Kimiblock in https://github.com/Kraftland/portable-init/pull/78

# 20.0

Portable Neoteny is our latest release for a fast, private and modern Linux desktop sandbox.

Under the hood, a rewrite allows us to make new advancements, both in elegancy and performance. SECCOMP handling has also been reworked, including dedicated-thread support for unotify and better handling of non-native system calls. Those calls now terminate the offending thread instead of quietly returning `ENOSYS`.

There’s also a pile of fixes around process spawning, initialization, channels, PTYs, and long-running sessions. Init is less likely to get stuck after running for days, panics are handled properly, and secondary instances should no longer hang when they hit prohibited system calls. Starting the primary and secondary instances together is more reliable too, even when Init is slow to start.

TUI applications would also receive a major quality of life improvement. Console is now handled inside Portable via a unified way, fixing inappropriate ioctls for bash while allowing other shell programs like fish to operate normally. The terminal will now adjust it's size at real time, following your input precisely. There is no more distinctive "defects" on secondary instances. And Portable will now allocate pesudo-terminals on demand.

Security continues to be our top-priority. Portable now supports the Wayland Security Context V1 protocol for compositors to limit privileged protocols from sandboxed applications. In addition to Wayland side of improvements, the D-Bus IPC access has also been tightened up. D-Bus proxies now have even more limited access to the host, and session bus would no longer allow querying peer information for the vast majority of services.

If you are using a supported desktop environment, Portable will now display background status of applications. This allows you to see running instances at a glance.

This release is dedicated to our puppet, may he rest in the heavenly world.

## Breaking Changes:
- Removed deprecated configuration fields, including `privacy.camera`, `privacy.input`, `system.gameMode` and `system.virtualization`. Please migrate to the unified device allow array. [#1034](https://github.com/Kraftland/portable/pull/1034)
- Removed toggle for process tracking, it is now always enabled. [#1034](https://github.com/Kraftland/portable/pull/1034)
- Default configuration changes. [#1035](https://github.com/Kraftland/portable/pull/1035)
	- KDE status indicator	-> `false`
	- Classic Notifications	-> `false`
	- Network		-> `false`

## Notable non-breaking changes:
- Display protocol:
	- The native display protocol will always be enabled
	- Wayland socket is now mounted at `/run/wayland`
- The lockdown section can now be controlled in a fine-grained fashion.
- The primary GPU is now determined with boot display attribute value, rather than connector status. Allowing multi-GPU multi-head system to operate optimally ([#1072](https://github.com/Kraftland/portable/pull/1072))
- The machine-id used to reliably identify users has been randomised per-sandbox. Moreover, most D-Bus endpoints are locked down to avoid obtaining the true host ID, with the exception of Fcitx Portal.

## Improvements:
- Implemented overlay execution for D-Bus activation
- Made seccomp filter compilation asynchronous to avoid blocking
- Made seccomp unotify run in an exclusive thread
- Made seccomp list compiling run in a blocking thread to improve performance on single-core systems
- Made uclamp writing run in a blocking thread to improve performance
- Removed deprecated logic in process spawner to improve performance
- Fixed a possible situation where init may panic but continue running
- Properly handled channel send error in spawner
- Properly handled OpenPty errors
- The `io_uring_setup` system call is now allowed
- It is now less likely for Init to be stuck when running for a few days
- Non-native system calls will now cause the thread to be killed, rather than returning ENOSYS silently.
- The D-Bus proxy has been more properly restricted from other local processes.
- Portal responses has been locked down more appropriately.
- Fixed an issue with D-Bus filtering where legacy notification action would not trigger anything.
- The PulseAudio server is being parsed rather than assuming default path
- The PulseAudio server is activated before starting sandbox
- Portable now utilises the wp-security-context-v1 protocol to provide a secure way of window identification
- Secondary instances are now streaming to the console via PTY, and will automatically re-scale their terminal size
- It is now possible to disable certain components of Portable by subsystem.
- Fixed a bug causing secondary instances to stuck while calling prohibited system calls.
- Each instance now has a new session. Console is given as controlling terminal. Fixes various shell implementations not launching.
- When starting the Primary and secondary instance at once, it is now much less likely to drop AuxStart message due to Init starting slow.
- Warns about outdated version of Init
- When starting Portable without a valid terminal, it will no longer allocate new pairs of pesudo-terminal
- When using a supported desktop environment, Portable will display the sandbox status in _Background Apps_ area.
- The inappropriate ioctl error has been fixed and other shells like fish is now able to run without issue. Furthermore, you should now see TUI applications more "compliant" regarding input handling.
- Sandboxed session bus cannot speculate host process via D-Bus. Obtaining information regarding the remote service (such as Machine ID, PID, credentials) are now prevented, except for Fcitx input portal that awaits more documentation.
- UnifiedPush support has been more locked down.
- Portable now operates faster due to LTO usage.

## Internal Changes

### 20.0
#### Daemon
* fix coloured output by @Kimiblock in https://github.com/Kraftland/portable/pull/1275
* session bus: rework StatusNotifier proxy by @Kimiblock in https://github.com/Kraftland/portable/pull/1276
* session bus: allow registering instance number up to 5 by @Kimiblock in https://github.com/Kraftland/portable/pull/1277
* properly sandbox StatusNotifierWatcher bus name by @Kimiblock in https://github.com/Kraftland/portable/pull/1278
* Remove legacy daemon by @Kimiblock in https://github.com/Kraftland/portable/pull/1274

### 20.rc

#### Daemon
* workflow: explicitly build debug / release version by @Kimiblock in https://github.com/Kraftland/portable/pull/1269
* example config: fix parsing by @Kimiblock in https://github.com/Kraftland/portable/pull/1270
* logger: don't print error on terminal status by @Kimiblock in https://github.com/Kraftland/portable/pull/1271
* migrate logger configuration discovery to a separate module by @Kimiblock in https://github.com/Kraftland/portable/pull/1272

#### Init
* cargo: enable LTO for release profile by @Kimiblock in https://github.com/Kraftland/portable-init/pull/74
* rust: build release in workflow too by @Kimiblock in https://github.com/Kraftland/portable-init/pull/75

### 20.beta.4

#### Daemon
* start_transient: disable core dumping unless debug mode is enabled by @Kimiblock in https://github.com/Kraftland/portable/pull/1262
* don't manually bind /dev/input by @Kimiblock in https://github.com/Kraftland/portable/pull/1263
* separate seccomp whitelist and landlock by @Kimiblock in https://github.com/Kraftland/portable/pull/1264
* console: initialise pty dimentions on startup by @Kimiblock in https://github.com/Kraftland/portable/pull/1265
* overlay-usr: mount lspci as true by @Kimiblock in https://github.com/Kraftland/portable/pull/1266
* feat: private per-app machine-id by @Kimiblock in https://github.com/Kraftland/portable/pull/1267

#### Init
* split landlock and seccomp whitelisting by @Kimiblock in https://github.com/Kraftland/portable-init/pull/73

### 20.beta.3
#### Daemon
* envs: load XDG envs by @Kimiblock in https://github.com/Kraftland/portable/pull/1250
* misc bug fixes by @Kimiblock in https://github.com/Kraftland/portable/pull/1251
* misc fixes by @Kimiblock in https://github.com/Kraftland/portable/pull/1252
* session: allow Fcitx portal calls by @Kimiblock in https://github.com/Kraftland/portable/pull/1254
* tray fixes by @Kimiblock in https://github.com/Kraftland/portable/pull/1255
* session bus: allow broadcast from the settings portal by @Kimiblock in https://github.com/Kraftland/portable/pull/1256
* spawn: disable RestrictSUIDGUID for bubblewrap to work by @Kimiblock in https://github.com/Kraftland/portable/pull/1257
* bump Init by @Kimiblock in https://github.com/Kraftland/portable/pull/1258

#### Init
* tray: return error when StatusNotifierWatcher is not running by @Kimiblock in https://github.com/Kraftland/portable-init/pull/69
* ipc: remove TrayWake methods by @Kimiblock in https://github.com/Kraftland/portable-init/pull/70
* seccomp: split list compilation into a module by @Kimiblock in https://github.com/Kraftland/portable-init/pull/71
* rework seccomp system by @Kimiblock in https://github.com/Kraftland/portable-init/pull/72

### 20.beta.2
#### Daemon
* main: remove the consts module and read version from env! macro by @Kimiblock in https://github.com/Kraftland/portable/pull/1246
* envs: skip lines starting with hashtag by @Kimiblock in https://github.com/Kraftland/portable/pull/1247
* logger: revert debug assertions by @Kimiblock in https://github.com/Kraftland/portable/pull/1248

### 20.beta

#### Daemon
* ipc: fix file passthrough by @Kimiblock in https://github.com/Kraftland/portable/pull/1227
* system subsystem: separate binary overlay binding by @Kimiblock in https://github.com/Kraftland/portable/pull/1228
* bin: error out if overlay is missing by @Kimiblock in https://github.com/Kraftland/portable/pull/1229
* Documents Portal: properly sandbox methods and interfaces by @Kimiblock in https://github.com/Kraftland/portable/pull/1230
* session bus: harden AppMenu Registrar service by @Kimiblock in https://github.com/Kraftland/portable/pull/1231
* a11y: disable the SEE policy for a11y service by @Kimiblock in https://github.com/Kraftland/portable/pull/1232
* session: drop SEE and TALK policy, add UP support (once again) by @Kimiblock in https://github.com/Kraftland/portable/pull/1233
* config: remove the version directive by @Kimiblock in https://github.com/Kraftland/portable/pull/1234
* gpu: handle other boot_display values by @Kimiblock in https://github.com/Kraftland/portable/pull/1236
* session bus: fix notification portal action invocation by @Kimiblock in https://github.com/Kraftland/portable/pull/1237
* forward: forward QT_* variables by @Kimiblock in https://github.com/Kraftland/portable/pull/1239
* cargo: enable LTO in release builds by @Kimiblock in https://github.com/Kraftland/portable/pull/1240
* unbust terminal resize stream by @Kimiblock in https://github.com/Kraftland/portable/pull/1241
* forward: pass through TERM variable by @Kimiblock in https://github.com/Kraftland/portable/pull/1242
* config: rename fields per new configuration by @Kimiblock in https://github.com/Kraftland/portable/pull/1235
* envs: port over the user environment overriding subsystem by @Kimiblock in https://github.com/Kraftland/portable/pull/1243
* forward: remove QT related vars by @Kimiblock in https://github.com/Kraftland/portable/pull/1244


#### Init
* spawn: unset TERM on Direct invocation by @Kimiblock in https://github.com/Kraftland/portable-init/pull/68

### 20.alpha

#### Daemon
* init crate by @Kimiblock in https://github.com/Kraftland/portable/pull/1033
* implement configuration deserializer by @Kimiblock in https://github.com/Kraftland/portable/pull/1034
* implement default values for configuration by @Kimiblock in https://github.com/Kraftland/portable/pull/1035
* config: implement outside struct Config by @Kimiblock in https://github.com/Kraftland/portable/pull/1036
* daemon: scale StatusNotifier with CPU core count by @Kimiblock in https://github.com/Kraftland/portable/pull/1038
* next: cargo workspaces by @Kimiblock in https://github.com/Kraftland/portable/pull/1039
* build(deps): bump golang.org/x/term from 0.44.0 to 0.45.0 in /lib/daemon by @dependabot[bot] in https://github.com/Kraftland/portable/pull/1020
* bump NEWS by @Kimiblock in https://github.com/Kraftland/portable/pull/1041
* include legacy_conf in deps by @Kimiblock in https://github.com/Kraftland/portable/pull/1042
* update legacy config by @Kimiblock in https://github.com/Kraftland/portable/pull/1043
* next: init logger + stop worker + legacy fun deserialization by @Kimiblock in https://github.com/Kraftland/portable/pull/1044
* logger: implement terminal detection and no colour pref by @Kimiblock in https://github.com/Kraftland/portable/pull/1045
* logger: implement console restore by @Kimiblock in https://github.com/Kraftland/portable/pull/1046
* stop: await from future by @Kimiblock in https://github.com/Kraftland/portable/pull/1047
* logger: get colour status + listen on SIGINT by @Kimiblock in https://github.com/Kraftland/portable/pull/1048
* stop: listen for SIGTERM as well by @Kimiblock in https://github.com/Kraftland/portable/pull/1049
* logger: implement colour detection by @Kimiblock in https://github.com/Kraftland/portable/pull/1050
* logger: work together with stop() by @Kimiblock in https://github.com/Kraftland/portable/pull/1051
* make use of logging daemon by @Kimiblock in https://github.com/Kraftland/portable/pull/1052
* next: read TOML config by @Kimiblock in https://github.com/Kraftland/portable/pull/1053
* epic: read config using new modules by @Kimiblock in https://github.com/Kraftland/portable/pull/1054
* xdg: define struct and implement runtime() call by @Kimiblock in https://github.com/Kraftland/portable/pull/1056
* xdg: implement home and config_home by @Kimiblock in https://github.com/Kraftland/portable/pull/1057
* xdg: publish runtime and home fields by @Kimiblock in https://github.com/Kraftland/portable/pull/1058
* xdg: implement get() for XdgDirs by @Kimiblock in https://github.com/Kraftland/portable/pull/1059
* logger: align tabs by @Kimiblock in https://github.com/Kraftland/portable/pull/1060
* spawn XDG base directories by @Kimiblock in https://github.com/Kraftland/portable/pull/1061
* epic: implement the udev bits by @Kimiblock in https://github.com/Kraftland/portable/pull/1062
* restructure devices module by @Kimiblock in https://github.com/Kraftland/portable/pull/1063
* types: abstract bind type by @Kimiblock in https://github.com/Kraftland/portable/pull/1064
* next: implement path translation by @Kimiblock in https://github.com/Kraftland/portable/pull/1065
* xdg: implement DATA_HOME by @Kimiblock in https://github.com/Kraftland/portable/pull/1066
* translator: implement a better translation approach by @Kimiblock in https://github.com/Kraftland/portable/pull/1068
* translator: implement async trait for PathBuf by @Kimiblock in https://github.com/Kraftland/portable/pull/1069
* types: implement deduplication trait for BindRules by @Kimiblock in https://github.com/Kraftland/portable/pull/1070
* epic: implement device enumerator and boot display detection by @Kimiblock in https://github.com/Kraftland/portable/pull/1072
* bump init submodule by @Kimiblock in https://github.com/Kraftland/portable/pull/1073
* GPU: implement card and renderer association by @Kimiblock in https://github.com/Kraftland/portable/pull/1074
* devices: implement subsystem with devtype filtering by @Kimiblock in https://github.com/Kraftland/portable/pull/1075
* gpu: implement enumerate GPUs function by @Kimiblock in https://github.com/Kraftland/portable/pull/1076
* move module definitions into lib.rs by @Kimiblock in https://github.com/Kraftland/portable/pull/1077
* gpu: implement vendor detection by @Kimiblock in https://github.com/Kraftland/portable/pull/1078
* gpu: implement /dev nvidia discovery by @Kimiblock in https://github.com/Kraftland/portable/pull/1079
* next: include GPU test by @Kimiblock in https://github.com/Kraftland/portable/pull/1080
* types: introduce tmpfs mount by @Kimiblock in https://github.com/Kraftland/portable/pull/1081
* gpu: support drm nodes under /sys by @Kimiblock in https://github.com/Kraftland/portable/pull/1082
* gpu: handle errors gracefully by @Kimiblock in https://github.com/Kraftland/portable/pull/1083
* devices: implement bind_udev_device by @Kimiblock in https://github.com/Kraftland/portable/pull/1084
* gpu: implement active gpus detection by @Kimiblock in https://github.com/Kraftland/portable/pull/1085
* initial mockup of environment holder by @Kimiblock in https://github.com/Kraftland/portable/pull/1086
* logger: create type alias for log channel by @Kimiblock in https://github.com/Kraftland/portable/pull/1087
* GPU: implement NVIDIA bits by @Kimiblock in https://github.com/Kraftland/portable/pull/1088
* move config_* into submodule by @Kimiblock in https://github.com/Kraftland/portable/pull/1089
* config: introduce async exists helper by @Kimiblock in https://github.com/Kraftland/portable/pull/1090
* config: implement path finder for TOML config by @Kimiblock in https://github.com/Kraftland/portable/pull/1091
* config: implement default traits for config by @Kimiblock in https://github.com/Kraftland/portable/pull/1092
* refactor: wrap logic in run() to have a nice error message by @Kimiblock in https://github.com/Kraftland/portable/pull/1093
* main: remove unused wait by @Kimiblock in https://github.com/Kraftland/portable/pull/1094
* config: stop guessing TOML path by @Kimiblock in https://github.com/Kraftland/portable/pull/1095
* config: migrate bash config to new path finder by @Kimiblock in https://github.com/Kraftland/portable/pull/1096
* ipc: fix init and introduce Info interface by @Kimiblock in https://github.com/Kraftland/portable/pull/1097
* ipc: provide interfaces by @Kimiblock in https://github.com/Kraftland/portable/pull/1098
* register bus connection on the main function by @Kimiblock in https://github.com/Kraftland/portable/pull/1099
* main: hint about aux mode by @Kimiblock in https://github.com/Kraftland/portable/pull/1100
* gate systemd feature behind default by @Kimiblock in https://github.com/Kraftland/portable/pull/1101
* spawn: implement instance ID collision detector for flatpak by @Kimiblock in https://github.com/Kraftland/portable/pull/1102
* the instance_id u32 does not need to be mutable by @Kimiblock in https://github.com/Kraftland/portable/pull/1103
* console: implement new() by @Kimiblock in https://github.com/Kraftland/portable/pull/1104
* cargo: require zbus-systemd by @Kimiblock in https://github.com/Kraftland/portable/pull/1105
* start_transient: port some properties over by @Kimiblock in https://github.com/Kraftland/portable/pull/1106
* start_transient: port notify access by @Kimiblock in https://github.com/Kraftland/portable/pull/1107
* port NoNewPrivileges over by @Kimiblock in https://github.com/Kraftland/portable/pull/1108
* port KillMode over by @Kimiblock in https://github.com/Kraftland/portable/pull/1109
* port IPAccounting over by @Kimiblock in https://github.com/Kraftland/portable/pull/1110
* port the rest of props over by @Kimiblock in https://github.com/Kraftland/portable/pull/1111
* types: define type for exporting file descriptor to downstream by @Kimiblock in https://github.com/Kraftland/portable/pull/1112
* wire ExecStartEx to use no-setuid by @Kimiblock in https://github.com/Kraftland/portable/pull/1113
* typo fix by @Kimiblock in https://github.com/Kraftland/portable/pull/1114
* next: drop FD, pass $HOME by @Kimiblock in https://github.com/Kraftland/portable/pull/1115
* BindType: expose OverlayFS mounting and implement to_cmdline by @Kimiblock in https://github.com/Kraftland/portable/pull/1116
* types: implement VFS type devtmpfs by @Kimiblock in https://github.com/Kraftland/portable/pull/1117
* types: implement VFS type procfs by @Kimiblock in https://github.com/Kraftland/portable/pull/1118
* types: implement tmpfs with mode and size via VFS enum by @Kimiblock in https://github.com/Kraftland/portable/pull/1119
* implement mqueue mounting by @Kimiblock in https://github.com/Kraftland/portable/pull/1120
* create D-Bus access abstraction by @Kimiblock in https://github.com/Kraftland/portable/pull/1121
* types: map BindRules with type alias by @Kimiblock in https://github.com/Kraftland/portable/pull/1122
* epic: port and enhance bus sandboxing by @Kimiblock in https://github.com/Kraftland/portable/pull/1123
* bus: wire up bus rule generation to new() by @Kimiblock in https://github.com/Kraftland/portable/pull/1125
* bus: implement the Start method by @Kimiblock in https://github.com/Kraftland/portable/pull/1126
* audio: implement server address parsing and activation by @Kimiblock in https://github.com/Kraftland/portable/pull/1127
* devices: deduplicate rules by default by @Kimiblock in https://github.com/Kraftland/portable/pull/1128
* camera: implement scan by @Kimiblock in https://github.com/Kraftland/portable/pull/1129
* display: introduce skeleton by @Kimiblock in https://github.com/Kraftland/portable/pull/1130
* suppress unused result by @Kimiblock in https://github.com/Kraftland/portable/pull/1131
* don't use async in public traits by @Kimiblock in https://github.com/Kraftland/portable/pull/1132
* bind: implement display protocol abstraction by @Kimiblock in https://github.com/Kraftland/portable/pull/1133
* x11: implement xauth detection by @Kimiblock in https://github.com/Kraftland/portable/pull/1134
* display enablement: X11 by @Kimiblock in https://github.com/Kraftland/portable/pull/1135
* display: Wayland and session type support by @Kimiblock in https://github.com/Kraftland/portable/pull/1136
* introduce Runtime Paths by @Kimiblock in https://github.com/Kraftland/portable/pull/1138
* wayland: security context v1 by @Kimiblock in https://github.com/Kraftland/portable/pull/1139
* display: make use of Wayland security context by @Kimiblock in https://github.com/Kraftland/portable/pull/1140
* epic: abstract bind generation into subsystems by @Kimiblock in https://github.com/Kraftland/portable/pull/1141
* implement Input device subsystem by @Kimiblock in https://github.com/Kraftland/portable/pull/1142
* xdg: implement data_dirs by @Kimiblock in https://github.com/Kraftland/portable/pull/1143
* subsystems: implement desktop file writing by @Kimiblock in https://github.com/Kraftland/portable/pull/1144
* stop: use spawn_blocking since they are not async by @Kimiblock in https://github.com/Kraftland/portable/pull/1145
* dirs: implement leftover removal by @Kimiblock in https://github.com/Kraftland/portable/pull/1146
* dirs: implement Flatpak dirs by @Kimiblock in https://github.com/Kraftland/portable/pull/1147
* bus: change the trait to implement Proxy by @Kimiblock in https://github.com/Kraftland/portable/pull/1148
* bus: implement at-spi accessibility proxy by @Kimiblock in https://github.com/Kraftland/portable/pull/1149
* subsystem: mask by @Kimiblock in https://github.com/Kraftland/portable/pull/1150
* move config into the pref subsystem by @Kimiblock in https://github.com/Kraftland/portable/pull/1151
* console: return slave's pts name by @Kimiblock in https://github.com/Kraftland/portable/pull/1152
* spawn: attach pty to the process by @Kimiblock in https://github.com/Kraftland/portable/pull/1153
* runtime subsystem: define types by @Kimiblock in https://github.com/Kraftland/portable/pull/1154
* epic: Cmdline parsing by @Kimiblock in https://github.com/Kraftland/portable/pull/1155
* ipc: Notifications by @Kimiblock in https://github.com/Kraftland/portable/pull/1156
* share_file: implement helper alive ping by @Kimiblock in https://github.com/Kraftland/portable/pull/1157
* portals: export legacy_notif by @Kimiblock in https://github.com/Kraftland/portable/pull/1158
* share_file: implement warning systems of Init presence by @Kimiblock in https://github.com/Kraftland/portable/pull/1159
* runtime: implement file sharing logic by @Kimiblock in https://github.com/Kraftland/portable/pull/1160
* ipc: return connection on secondary by @Kimiblock in https://github.com/Kraftland/portable/pull/1161
* ipc: split up register and connect function by @Kimiblock in https://github.com/Kraftland/portable/pull/1162
* ipc: implement stop app by @Kimiblock in https://github.com/Kraftland/portable/pull/1163
* main: handle Quit cmdline by @Kimiblock in https://github.com/Kraftland/portable/pull/1164
* ipc: define info to pass down via Bus IPC by @Kimiblock in https://github.com/Kraftland/portable/pull/1165
* pref: drop show stats by @Kimiblock in https://github.com/Kraftland/portable/pull/1166
* info: also add in uclamp by @Kimiblock in https://github.com/Kraftland/portable/pull/1167
* dirs: implement DocumentPortal path by @Kimiblock in https://github.com/Kraftland/portable/pull/1168
* user subsystem: bind home by @Kimiblock in https://github.com/Kraftland/portable/pull/1169
* documnts: publish per-app instance by @Kimiblock in https://github.com/Kraftland/portable/pull/1170
* subsystems: introduce system binding by @Kimiblock in https://github.com/Kraftland/portable/pull/1171
* bind: import the system subsystem by @Kimiblock in https://github.com/Kraftland/portable/pull/1172
* bind: make use of the system bind subsystem by @Kimiblock in https://github.com/Kraftland/portable/pull/1173
* subsystems: bind devices by @Kimiblock in https://github.com/Kraftland/portable/pull/1174
* bind: activate the display subsystem by @Kimiblock in https://github.com/Kraftland/portable/pull/1175
* dirs: portable runtime: implement shallow clone via std::sync::Arc by @Kimiblock in https://github.com/Kraftland/portable/pull/1177
* bind: convert runtime_dir to Arc pointer by @Kimiblock in https://github.com/Kraftland/portable/pull/1178
* subsystems: enable masking by @Kimiblock in https://github.com/Kraftland/portable/pull/1179
* translate: use atomic arc reference by @Kimiblock in https://github.com/Kraftland/portable/pull/1180
* subsystem: bring up by @Kimiblock in https://github.com/Kraftland/portable/pull/1181
* subsystems: handle debug-shell request by @Kimiblock in https://github.com/Kraftland/portable/pull/1182
* dirs: use Arc pointers by @Kimiblock in https://github.com/Kraftland/portable/pull/1183
* main: make use of the bind subsystem by @Kimiblock in https://github.com/Kraftland/portable/pull/1184
* main: bring up the D-Bus proxy by @Kimiblock in https://github.com/Kraftland/portable/pull/1185
* publish init info by @Kimiblock in https://github.com/Kraftland/portable/pull/1186
* ipc: strip trailing NUL byte from Document Portal by @Kimiblock in https://github.com/Kraftland/portable/pull/1187
* gpu: handle NVIDIA driver name properly by @Kimiblock in https://github.com/Kraftland/portable/pull/1188
* bus: fixes by @Kimiblock in https://github.com/Kraftland/portable/pull/1189
* spawn: build cmdline by @Kimiblock in https://github.com/Kraftland/portable/pull/1190
* spawn: implement console streaming by @Kimiblock in https://github.com/Kraftland/portable/pull/1191
* bring up the main system by @Kimiblock in https://github.com/Kraftland/portable/pull/1192
* rework the GPU binding system by @Kimiblock in https://github.com/Kraftland/portable/pull/1193
* rework the console streaming infrastructure by @Kimiblock in https://github.com/Kraftland/portable/pull/1194
* envs: forward XDG_ACTIVATION_TOKEN by @Kimiblock in https://github.com/Kraftland/portable/pull/1195
* D-Bus: introduce auxiliary mode by @Kimiblock in https://github.com/Kraftland/portable/pull/1196
* Next: bug fixes by @Kimiblock in https://github.com/Kraftland/portable/pull/1197
* devices subsystem: fix devlinks handling by @Kimiblock in https://github.com/Kraftland/portable/pull/1199
* epic: Swap out the Go version for Rust Portable by @Kimiblock in https://github.com/Kraftland/portable/pull/1198
* GPU: zink by @Kimiblock in https://github.com/Kraftland/portable/pull/1200
* GPU: bind the parent device by @Kimiblock in https://github.com/Kraftland/portable/pull/1201
* bus: mount a compatibility D-Bus socket at /run/sessionBus by @Kimiblock in https://github.com/Kraftland/portable/pull/1202
* ipc: drop legacy Info endpoint by @Kimiblock in https://github.com/Kraftland/portable/pull/1203
* unify environment forwarding by @Kimiblock in https://github.com/Kraftland/portable/pull/1204
* console: buffer fix by @Kimiblock in https://github.com/Kraftland/portable/pull/1205
* tray fixes by @Kimiblock in https://github.com/Kraftland/portable/pull/1206
* cmdline: only share network namespace when network is allowed by @Kimiblock in https://github.com/Kraftland/portable/pull/1208
* bump init by @Kimiblock in https://github.com/Kraftland/portable/pull/1209
* quit: fix return type of the bus name by @Kimiblock in https://github.com/Kraftland/portable/pull/1210
* bump init by @Kimiblock in https://github.com/Kraftland/portable/pull/1211
* stop: migrate to async execution and don't rely on thread block by @Kimiblock in https://github.com/Kraftland/portable/pull/1212
* subsystem: introduce console for terminal detection by @Kimiblock in https://github.com/Kraftland/portable/pull/1213
* bump init by @Kimiblock in https://github.com/Kraftland/portable/pull/1214
* ipc: support silent start by @Kimiblock in https://github.com/Kraftland/portable/pull/1215
* terminate service after exit by @Kimiblock in https://github.com/Kraftland/portable/pull/1216
* try to unbust security context by @Kimiblock in https://github.com/Kraftland/portable/pull/1217
* feat: Background Portal status by @Kimiblock in https://github.com/Kraftland/portable/pull/1218
* update news by @Kimiblock in https://github.com/Kraftland/portable/pull/1219
* documents: implement the List call by @Kimiblock in https://github.com/Kraftland/portable/pull/1220
* documents: expose the list function by @Kimiblock in https://github.com/Kraftland/portable/pull/1221
* documents: support the Delete action by @Kimiblock in https://github.com/Kraftland/portable/pull/1222
* main: make use of permission reset by @Kimiblock in https://github.com/Kraftland/portable/pull/1223
* logger: use biased tokio selection to always process log message first by @Kimiblock in https://github.com/Kraftland/portable/pull/1224
* cmdline: support opening sandbox home by @Kimiblock in https://github.com/Kraftland/portable/pull/1225


**Full Changelog**: https://github.com/Kraftland/portable/compare/18.0.1...20.alpha

#### Legacy configuration deserialiser
* de: remove unused imports by @Kimiblock in https://github.com/Kimiblock/portable-legacyconf/pull/1
* define config and deserializer for commands by @Kimiblock in https://github.com/Kimiblock/portable-legacyconf/pull/2
* define a legacy config struct by @Kimiblock in https://github.com/Kimiblock/portable-legacyconf/pull/3
* define complete config types by @Kimiblock in https://github.com/Kimiblock/portable-legacyconf/pull/4
* def: publish fields by @Kimiblock in https://github.com/Kimiblock/portable-legacyconf/pull/5
* config: deserialize Wayland by @Kimiblock in https://github.com/Kimiblock/portable-legacyconf/pull/6
* def: make several configurations default to true by @Kimiblock in https://github.com/Kimiblock/portable-legacyconf/pull/7
* test: decode standard Komikku config by @Kimiblock in https://github.com/Kimiblock/portable-legacyconf/pull/8
* lib: export config public by @Kimiblock in https://github.com/Kimiblock/portable-legacyconf/pull/9
* config_def: define default values for keys by @Kimiblock in https://github.com/Kimiblock/portable-legacyconf/pull/10
* update cargo info by @Kimiblock in https://github.com/Kimiblock/portable-legacyconf/pull/11
* specify license by @Kimiblock in https://github.com/Kimiblock/portable-legacyconf/pull/12

#### Init
* seccomp: run in a native OS thread because seccomp unotify is blocking by @Kimiblock in https://github.com/Kraftland/portable-init/pull/39
* envs: simplify lockdown env parsing by @Kimiblock in https://github.com/Kraftland/portable-init/pull/40
* seccomp: make filter compilation async by @Kimiblock in https://github.com/Kraftland/portable-init/pull/41
* spawn: log fatally first, then panic by @Kimiblock in https://github.com/Kraftland/portable-init/pull/42
* seccomp: spawn blocking thread for list compilation by @Kimiblock in https://github.com/Kraftland/portable-init/pull/43
* uclamp: spawn a blocking thread for uclamp writing because it's IO in… by @Kimiblock in https://github.com/Kraftland/portable-init/pull/44
* spawn: rip out unused streaming directory logic by @Kimiblock in https://github.com/Kraftland/portable-init/pull/45
* spawn: halt execution on landlock rules failure by @Kimiblock in https://github.com/Kraftland/portable-init/pull/46
* spawn: properly handle counter error by @Kimiblock in https://github.com/Kraftland/portable-init/pull/47
* spawn: properly handle openpty errors by @Kimiblock in https://github.com/Kraftland/portable-init/pull/48
* seccomp: allow io_uring_setup by @Kimiblock in https://github.com/Kraftland/portable-init/pull/50
* cargo: use async features by @Kimiblock in https://github.com/Kraftland/portable-init/pull/51
* seccomp: specify bad arch action to kill thread, and handle magic sys… by @Kimiblock in https://github.com/Kraftland/portable-init/pull/52
* seccomp: allow io_uring_enter as async_io syscall by @Kimiblock in https://github.com/Kraftland/portable-init/pull/53
* envs: get appID via cmdline, and others via D-Bus IPC by @Kimiblock in https://github.com/Kraftland/portable-init/pull/55
* console: rework by @Kimiblock in https://github.com/Kraftland/portable-init/pull/56
* ipc: support activating tray by @Kimiblock in https://github.com/Kraftland/portable-init/pull/57
* seccomp: load filter to the whole process by @Kimiblock in https://github.com/Kraftland/portable-init/pull/58
* tray fixes by @Kimiblock in https://github.com/Kraftland/portable-init/pull/59
* spawn: use pre_exec to handle console streaming by @Kimiblock in https://github.com/Kraftland/portable-init/pull/60
* spawn: remove unused attempt by @Kimiblock in https://github.com/Kraftland/portable-init/pull/61
* update dependencies by @Kimiblock in https://github.com/Kraftland/portable-init/pull/62
* apply landlock to all threads using ABI v8 by @Kimiblock in https://github.com/Kraftland/portable-init/pull/63
* spawn: dynamically detect if current master instance is direct or pty by @Kimiblock in https://github.com/Kraftland/portable-init/pull/64
* ipc: report cargo ver by @Kimiblock in https://github.com/Kraftland/portable-init/pull/65
* ipc: advertise silent start by @Kimiblock in https://github.com/Kraftland/portable-init/pull/66
* counter: Unify notification sender and add Portal Background Status support by @Kimiblock in https://github.com/Kraftland/portable-init/pull/67


**Full Changelog**: https://github.com/Kraftland/portable-init/compare/18.0...20.alpha

# 18.0 - Lawn

This release of Portable brings a prominent rewrite of the sandbox supervisor system, includes XDG activation protocol support, greatly reduces installed files, and much more. It sets a new bar for a secure and performant sandbox.

The new supervisor is carefully and thoughtfully engineered. It represents our vision for the future of sandboxing. It is responsive while feature-packed. In addition to existing security model from the Go version, we also introduced better system call filtering with allow-listing and custom return values for a smaller attack surface and better concealment of secure execution environment to malicious applications. The default error has also been changed from _Permision Denied_ to _ENOSYS_, which represents that kernel lacks support for said system call, allowing well-behaved applications to fall back gracefully.

Among a set of security features, there're also several quality of life changes for the Init and daemon. When launching multiple instances, Portable now streams the entire console rather than standard input, output and error, providing better integration and navigation for terminal applications. The supervisor will now reclaim expired files to avoid cluttering up shared directory, as well as offloading argument calculation to the daemon. The logging infrastructure has also been reworked to feature coloured output.

With all those new features, the average lifetime of supervisor went from 5.9 milliseconds to 5.4 milliseconds, bringing this release in line with the commitment of a fast, private, secure sandbox, for the Linux desktop.

## 18.rc

### Init
* seccomp: introduce a list of syscalls to fake status by @Kimiblock in https://github.com/Kraftland/portable-init/pull/32
* seccomp: expand the built-in list of syscall by @Kimiblock in https://github.com/Kraftland/portable-init/pull/33
* seccomp: deny keyring syscalls by default by @Kimiblock in https://github.com/Kraftland/portable-init/pull/34
* seccomp: allow mincore syscall by @Kimiblock in https://github.com/Kraftland/portable-init/pull/35
* seccomp: reply with ENOSYS to gracefully fallback application requests by @Kimiblock in https://github.com/Kraftland/portable-init/pull/36
* seccomp: use negative errors by @Kimiblock in https://github.com/Kraftland/portable-init/pull/37
* seccomp: add comments for mincore by @Kimiblock in https://github.com/Kraftland/portable-init/pull/38

## 18.beta
### Daemon
* introduce NEWS entry by @Kimiblock in https://github.com/Kraftland/portable/pull/1018
* next: remove advanced.landlock config key by @Kimiblock in https://github.com/Kraftland/portable/pull/1019
* multi-instance: disable append mode because extra arguments apply whi… by @Kimiblock in https://github.com/Kraftland/portable/pull/1022
* build(deps): bump golang.org/x/sys from 0.46.0 to 0.47.0 in /lib/daemon by @dependabot[bot] in https://github.com/Kraftland/portable/pull/1021
* init: bump to latest commit by @Kimiblock in https://github.com/Kraftland/portable/pull/1023

### Init:
* logger: call unwrap by @Kimiblock in https://github.com/Kraftland/portable-init/pull/23
* ipc: create shared directory only when missing by @Kimiblock in https://github.com/Kraftland/portable-init/pull/24
* ipc: resolve Portal responses using URL encoding by @Kimiblock in https://github.com/Kraftland/portable-init/pull/25
* next: implement idle inhibit by @Kimiblock in https://github.com/Kraftland/portable-init/pull/26
* seccomp: actually make use of cancel token, don't print mystic errors… by @Kimiblock in https://github.com/Kraftland/portable-init/pull/27
* feat: remove expired shared files automatically by @Kimiblock in https://github.com/Kraftland/portable-init/pull/28
* envs: while resolving commandline arguments, start loop with 1 or more items left by @Kimiblock in https://github.com/Kraftland/portable-init/pull/29
* seccomp: reply 0 to capset calls by @Kimiblock in https://github.com/Kraftland/portable-init/pull/30

## 18.alpha
### Daemon
* next: prepare for submodules by @Kimiblock in https://github.com/Kraftland/portable/pull/1002
* daemon: signal helper about debugging status by @Kimiblock in https://github.com/Kraftland/portable/pull/1007
* specify seccomp >= 2.6 requirement by @Kimiblock in https://github.com/Kraftland/portable/pull/1008
* daemon: pass debugging var to init by @Kimiblock in https://github.com/Kraftland/portable/pull/1009
* readConf: treat undefined flatpakInfo as true by @Kimiblock in https://github.com/Kraftland/portable/pull/1010
* daemon: pass runtime dir by @Kimiblock in https://github.com/Kraftland/portable/pull/1013
* epic: rewrite helper by @Kimiblock in https://github.com/Kraftland/portable/pull/1014
* rework packaging by @Kimiblock in https://github.com/Kraftland/portable/pull/1016
* init: checkout at alpha 2 by @Kimiblock in https://github.com/Kraftland/portable/pull/1017

### Changes from Init
* initial seccomp filtering by @Kimiblock in https://github.com/Kraftland/portable-init/pull/1
* add actions by @Kimiblock in https://github.com/Kraftland/portable-init/pull/2
* next: decode has_info by @Kimiblock in https://github.com/Kraftland/portable-init/pull/3
* next: landlock by @Kimiblock in https://github.com/Kraftland/portable-init/pull/4
* next: implement uclamp settings by @Kimiblock in https://github.com/Kraftland/portable-init/pull/6
* next: implement PID counter by @Kimiblock in https://github.com/Kraftland/portable-init/pull/7
* connect to session bus by @Kimiblock in https://github.com/Kraftland/portable-init/pull/8
* envs: load sandbox ID by @Kimiblock in https://github.com/Kraftland/portable-init/pull/9
* next: implement parser for _portableHelperExtraFiles by @Kimiblock in https://github.com/Kraftland/portable-init/pull/10
* actually parse pass files by @Kimiblock in https://github.com/Kraftland/portable-init/pull/11
* next: Graceful Shutdown by @Kimiblock in https://github.com/Kraftland/portable-init/pull/12
* next: preliminary IPC by @Kimiblock in https://github.com/Kraftland/portable-init/pull/13
* next: cmdline rewrite by @Kimiblock in https://github.com/Kraftland/portable-init/pull/14
* next: implement request fs access by @Kimiblock in https://github.com/Kraftland/portable-init/pull/15
* ipc: create shared directory first by @Kimiblock in https://github.com/Kraftland/portable-init/pull/17
* next: spawner logic by @Kimiblock in https://github.com/Kraftland/portable-init/pull/16
* landlock: compile rules first, then load rules right before spawning by @Kimiblock in https://github.com/Kraftland/portable-init/pull/18
* drop all OsString ref by @Kimiblock in https://github.com/Kraftland/portable-init/pull/19
* envs: don't add unknown files into map by @Kimiblock in https://github.com/Kraftland/portable-init/pull/20
* next: proper unotify impl by @Kimiblock in https://github.com/Kraftland/portable-init/pull/21
* next: drop async logging by @Kimiblock in https://github.com/Kraftland/portable-init/pull/22
* logger: call unwrap by @Kimiblock in https://github.com/Kraftland/portable-init/pull/23
* ipc: create shared directory only when missing by @Kimiblock in https://github.com/Kraftland/portable-init/pull/24
* ipc: resolve Portal responses using URL encoding by @Kimiblock in https://github.com/Kraftland/portable-init/pull/25

**Full Changelog**: https://github.com/Kraftland/portable-init/commits/18.0.alpha.2
