# curado's setup for Windows

`Curado.Setup` is a WinUI 3 window shaped like a turntable, with music and two styles: **Moderno** and **Sonidero**. The record barely turns while it waits, so its legend can be read; it gains speed with the install and reaches 33⅓ at the end, while the needle shows how much is left. `Package/AppxManifest.template.xml` is the package it installs.

What it does, its files, its rules and what is verified are in [The installers](../../docs/INSTALLER.md).

Built on its own it carries no package and is a labelled demonstration:

```powershell
dotnet build installer/windows/Curado.Setup
installer/windows/Curado.Setup/bin/Debug/net10.0-windows10.0.22000.0/win-x64/CuradoSetup.exe
```

`bun run windows:release` builds the real one. `NU9VE_SETUP_SILENT=1` opens it without sound, for scripts that only look at it.
