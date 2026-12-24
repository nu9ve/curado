using Microsoft.UI.Xaml;
using Nu9ve.Stage;

namespace Curado.Setup;

/// <summary><c>CuradoSetup.exe [--skin id] [--demo]</c>: the Setup's window, with nothing to install for now (<see cref="CuradoSetup"/>).</summary>
public static class Program
{
    [STAThread]
    static int Main(string[] args)
    {
        WinRT.ComWrappersSupport.InitializeComWrappers();
        return StageSetup.Run(args, "CuradoSetup.exe", null, CuradoSetup.Spec(), () => new App());
    }
}

public partial class App : Application
{
    public App() => InitializeComponent();

    protected override void OnLaunched(LaunchActivatedEventArgs args) => StageSetup.Open();
}
