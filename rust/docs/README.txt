Helper for Windows x64
https://github.com/Vanilla-SilQ-HD/Helper

Quit G-Helper and GHelper_Rust from the tray, then run Helper.exe.
The program can apply saved power, fan and GPU settings at startup.
It is unsigned. Use builds from the project repository.
Different ASUS models support different controls. The ASUS System
Control Interface driver is required for hardware writes.

Language
Right-click the tray icon and choose Language to switch without restarting.
Choose System Default to follow the Windows display language again.

Settings
Existing Rust profiles are reused in %APPDATA%\asus-laptop-control.
Portable settings next to the executable take priority, first Helper.json,
then asus-laptop-control.json. Copy an existing portable configuration
when moving to a new folder. Back up profiles before testing a new build.
The original G-Helper configuration supplies defaults for missing settings.

Updates
Helper checks for a newer stable release when the panel opens, at most
once per 12 hours while running. Confirm the prompt to install and restart.
Set "skip_updates" to true in your settings while Helper is closed to opt out.
The previous GHelper_Rust program uses a separate release channel.

Source and licensing
https://github.com/Vanilla-SilQ-HD/Helper/releases
The source for each public build is linked on its release page.
See LICENSE, NOTICE and THIRD-PARTY-LICENSES.txt for attribution and terms.
Helper is an independent fork of medking82/g-helper, based on seerge/g-helper.
