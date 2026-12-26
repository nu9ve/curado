using Microsoft.UI.Xaml;
using Nu9ve.Stage;

namespace Curado.Setup;

/// <summary>
/// <c>CuradoSetup.exe [--package x.msix] [--quiet] [--skin id] [--demo]</c>, also as <c>/quiet</c>. It installs the package
/// it carries inside, or the one beside it; with neither, or with <c>--demo</c>, it is a demonstration that writes nothing.
/// Arguments, installing and exit codes are the suite's (<see cref="StageSetup"/>); the words and the drawing are in
/// <see cref="CuradoSetup"/>, and what this PC already has in <see cref="InstalledCurado"/>.
/// </summary>
public static class Program
{
    [STAThread]
    static int Main(string[] args)
    {
        WinRT.ComWrappersSupport.InitializeComWrappers();
        return StageSetup.Run(args, "CuradoSetup.exe", "curado-*.msix", CuradoSetup.Spec, () => new App());
    }
}

public partial class App : Application
{
    public App() => InitializeComponent();

    protected override void OnLaunched(LaunchActivatedEventArgs args) => StageSetup.Open();
}
