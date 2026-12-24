# curado's native Setup for Windows

`Curado.Setup` is a WinUI 3 window shaped like a turntable, with music and two styles: **Moderno** and **Sonidero**. The record barely turns while it waits, so its legend can be read; it gains speed with the install and reaches 33⅓ at the end, while the needle shows how much is left.

**It is a demonstration.** It installs and writes nothing, and it says so on its first page. curado is installed by the NSIS installer in `src-tauri/windows` ([The Windows installer](../../docs/INSTALLER.md)), which this folder does not change or call.

| Path                                    | What it is                                                                           |
| --------------------------------------- | ------------------------------------------------------------------------------------ |
| `Curado.Setup/CuradoSetup.cs`           | Words, colors, outline and where the page goes                                       |
| `Curado.Setup/RecordScene.cs`           | The drawing: one screen of dots, the legend and the arm                              |
| `Curado.Setup/Assets/<style>`           | Two takes of the same music (calm and full), a strip of effects and the style's icon |
| `Curado.Setup/Assets/leyenda.png`       | The words around the label, drawn once                                               |
| `vendor/nu9ve-core/windows/Nu9ve.Stage` | The window, pages, sound and transparency, shared by the suite. Never edited here    |

Build and look at it, on Windows with the .NET 10 SDK:

```powershell
dotnet build installer/windows/Curado.Setup
installer/windows/Curado.Setup/bin/Debug/net10.0-windows10.0.22000.0/win-x64/CuradoSetup.exe
```

`NU9VE_SETUP_SILENT=1` opens it without sound, for scripts that only look at it.

## Before it can install

`Nu9ve.WinUI/Setup` installs MSIX packages and curado ships an NSIS installer. The proposal is in [curado on Windows within the suite](../../docs/SUITE-WINDOWS.md#phase-2-optional-a-shaped-setup-from-the-suite-base): run that installer silently (`/S`) and keep it as the owner of uninstalling. NSIS reports no percentage, so the bar must be honest about it. It also weighs far more than today's 4.7 MiB installer, because it carries .NET and the Windows App SDK. Adopting it is a maintainer decision and needs its own ADR.

Seen on Windows 11 (22000) at 100 %: both styles, progress, details and the end. Not tried: other scales, high contrast, Narrator, Windows 10, and listening to the music.
