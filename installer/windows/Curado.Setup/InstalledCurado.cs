using System.ComponentModel;
using System.Diagnostics;
using Microsoft.Win32;
using Nu9ve.Stage;

namespace Curado.Setup;

/// <summary>
/// The curado already on this PC: the one that is open, and the one the earlier NSIS installer left. This Setup never
/// closes curado, because it may be playing for people: it waits.
/// </summary>
static class InstalledCurado
{
    const string Executable = "curado.exe";

    /// <summary>What <see cref="StageSpec.Before"/> asks, every second and once more before installing.</summary>
    public static StageWait? Wait(StageLanguage language) => !IsOpen(Earlier()) ? null : new(
        language.Say("curado está abierto", "curado is open"),
        language.Say("Puede estar sonando, así que yo no lo cierro. Ciérralo cuando quieras, también desde su ícono junto al reloj, y sigo aquí mismo.",
            "It may be playing, so I won’t quit it. Quit when you like, including from its icon by the clock, and I’ll go on from here."))
    {
        Unattended = language.Say("Puede estar sonando. Ciérralo desde su ícono junto al reloj y vuelve a intentar.",
            "It may be playing. Quit from its icon by the clock and try again."),
    };

    /// <summary>Open from either installation. A build run from a checkout is not in the way of installing.</summary>
    static bool IsOpen(Previous? earlier)
    {
        foreach (var process in Process.GetProcessesByName(Path.GetFileNameWithoutExtension(Executable)))
            using (process)
            {
                string? path;
                try { path = process.MainModule?.FileName; }
                catch (Exception error) when (error is Win32Exception or InvalidOperationException) { continue; } // Another person's, or already gone.
                if (path is null) continue;
                if (path.Contains($@"\WindowsApps\{CuradoSetup.Identity}_", StringComparison.OrdinalIgnoreCase)) return true;
                if (earlier is not null && path.Equals(Path.Combine(earlier.Folder, Executable), StringComparison.OrdinalIgnoreCase)) return true;
            }
        return false;
    }

    // ---------- The one from the earlier installer ----------

    /// <summary>What the earlier installer wrote in Settings, Apps.</summary>
    public sealed record Previous(string Version, string Folder)
    {
        public string Uninstaller => Path.Combine(Folder, "uninstall.exe");
    }

    const string Entry = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\curado";

    /// <summary>The earlier installation, or null. Only one that is whole and nu9ve's: its uninstaller is going to run.</summary>
    public static Previous? Earlier()
    {
        try
        {
            using var key = Registry.CurrentUser.OpenSubKey(Entry);
            if (key?.GetValue("InstallLocation") is not string folder || key.GetValue("Publisher") is not "nu9ve") return null;
            folder = folder.Trim('"');
            if (!Path.IsPathFullyQualified(folder)) return null;
            var found = new Previous(key.GetValue("DisplayVersion") as string ?? "", folder);
            var registered = (key.GetValue("UninstallString") as string)?.Trim('"');
            return found.Uninstaller.Equals(registered, StringComparison.OrdinalIgnoreCase) && File.Exists(found.Uninstaller) ? found : null;
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException or System.Security.SecurityException) { return null; }
    }

    /// <summary>What <see cref="StageSpec.After"/> does: only one curado stays. The welcome page says it.</summary>
    public static StageWait? Left(StageLanguage language) => Earlier() is not { } earlier ? null
        : new(language.Say("Queda la instalación anterior", "The previous installation is still here"),
              language.Say($"Es curado {earlier.Version}, y salen dos en Inicio. La quito con su propio desinstalador. Tu biblioteca se queda.",
                  $"It’s curado {earlier.Version}, so both appear in Start. I’ll run its uninstaller. Your library stays."))
        {
            Act = new StageWaitAct(language.Say("Quitarla", "Remove it"), language.Say("Quitando la anterior", "Removing the previous version"),
                language.Say("Corre su propio desinstalador. Tu biblioteca y tus ajustes se quedan.",
                    "Its own uninstaller is running. You keep your library and settings."), () => Remove(language)) { Unattended = true },
            Unattended = language.Say($"Es curado {earlier.Version}. Quítala en Configuración, Aplicaciones, sin marcar que borre tu biblioteca.",
                $"Remove curado {earlier.Version} in Settings, Apps. Leave the option to delete your library unchecked."),
        };

    /// <summary>
    /// Runs its uninstaller with <c>/S</c>. Removing the library is a check box of its window, which <c>/S</c> never shows.
    /// It copies itself elsewhere and returns at once, so the end is that its entry and its file are gone.
    /// </summary>
    static string? Remove(StageLanguage language)
    {
        if (Earlier() is not { } earlier) return null;
        if (IsOpen(earlier)) return language.Say("curado está abierto. Ciérralo y vuelve a intentar.", "curado is open. Quit it and try again.");
        try { Process.Start(new ProcessStartInfo(earlier.Uninstaller, "/S") { UseShellExecute = false, WorkingDirectory = Path.GetTempPath() })?.Dispose(); }
        catch (Exception error) when (error is Win32Exception or IOException) { return ByHand(language); }
        for (var watch = Stopwatch.StartNew(); watch.Elapsed < TimeSpan.FromMinutes(1); Thread.Sleep(250))
            if (Earlier() is null) return null;
        return ByHand(language);
    }

    static string ByHand(StageLanguage language) => language.Say(
        "No pude quitarla. Hazlo en Configuración, Aplicaciones, sin marcar que borre tu biblioteca.",
        "I couldn’t remove it. Remove it in Settings, Apps. Leave the option to delete your library unchecked.");

    // ---------- What Windows needs ----------

    /// <summary>curado draws its window with WebView2. Windows 11 brings it, but it can be removed.</summary>
    public static string? Lacks(StageLanguage language)
    {
        const string client = @"Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
        foreach (var (root, path) in new[] { (Registry.LocalMachine, @"SOFTWARE\WOW6432Node\" + client), (Registry.CurrentUser, @"Software\" + client) })
        {
            using var key = root.OpenSubKey(path);
            if (key?.GetValue("pv") is string version && version is not ("" or "0.0.0.0")) return null;
        }
        return language.Say("Falta Microsoft Edge WebView2, con el que curado dibuja su ventana. Windows 11 lo trae; reinstálalo desde la página de Microsoft y vuelve a abrirme.",
            "curado needs Microsoft Edge WebView2 to draw its window. Windows 11 includes it. Reinstall it from Microsoft and open this setup again.");
    }
}
