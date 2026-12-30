using Nu9ve.Stage;
using Nu9ve.WinUI.Setup;
using Windows.Foundation;

namespace Curado.Setup;

/// <summary>
/// curado's Setup: a turntable. The record barely turns while it waits and reaches its 33⅓ at the end.
/// </summary>
static class CuradoSetup
{
    public const string Identity = "studio.curado.player";

    static string Asset(string style, string name) => Path.Combine(AppContext.BaseDirectory, "Assets", style, name);

    static readonly string[] effects = ["hover0", "hover1", "hover2", "select", "shift", "start", "tick0", "tick1", "tick2", "tick3", "tick4", "tick5", "tick6", "tick7", "tick8", "tick9", "done", "back", "open"];

    /// <summary>The generated icon, in every size; without it, the style's own, of 72 px.</summary>
    static string Icon(string style, string variant)
    {
        var made = Path.Combine(AppContext.BaseDirectory, "Assets", "icons", variant, "app.ico");
        return File.Exists(made) ? made : Asset(style, "app.ico");
    }

    static StageTrack Track(string style, double beat) =>
        new(Asset(style, "calma.m4a"), Asset(style, "lleno.m4a"), Asset(style, "efectos.m4a"), beat * 4, beat * 64, beat, 3.2, effects);

    const string Pixel = "ms-appx:///Assets/Jersey15-Regular.ttf#Jersey 15";

    static readonly (string Label, string Text) credits =
        ("Atribuciones", "Windows App SDK, .NET y Win2D (MIT, Microsoft) · Jersey 15 (OFL 1.1) · las bibliotecas de curado, con sus licencias en la carpeta licenses. Dibujos y música: curado.");

    // Microsoft lets an app carry these parts if whoever installs it agrees to terms that protect them.
    static readonly (string Label, string Text) terms =
        ("Términos", "Lleva partes del runtime de Visual C++ de Microsoft. Al instalar aceptas sus términos: visualstudio.microsoft.com/license-terms/vs2022-cruntime. También van con curado, en licenses\\THIRD-PARTY.txt.");

    /// <param name="isDemo">Without a package: it installs nothing, and says so.</param>
    public static StageSpec Spec(bool isDemo) => Spec(isDemo, isDemo ? null : InstalledCurado.Earlier());

    static StageSpec Spec(bool isDemo, InstalledCurado.Previous? earlier) => new()
    {
        Voice = new("curado", DataFolder: "%APPDATA%\\studio.curado.player"),
        Identity = Identity,
        Check = InstalledCurado.Lacks,
        Before = InstalledCurado.Wait,
        After = InstalledCurado.Left,
        Styles =
        [
            new()
            {
                Id = "curado", Label = "Moderno", AppName = "curado", Icon = Icon("curado", "bender"), Picture = Asset("curado", "icono.png"),
                Scene = () => new RecordScene(sonidero: false), Track = Track("curado", 60 / 102.0), Ready = "ya suena",
                Look = new()
                {
                    Ink = 0xFFEAF2, Paper = 0x260D26, Accent = 0xFF6F9A, Line = 0x8C4478, Selected = 0x4D1B46, Go = (0xFF8DB2, 0xFF5D93, 0x2A0716), Radius = 14,
                    TitleFont = Pixel, TitleSize = 31, BodySize = 13.5, Buttons = 0xFFEAF2,
                },
            },
            new()
            {
                Id = "sonidero", Label = "Sonidero", AppName = "curado", Icon = Icon("sonidero", "original"), Picture = Asset("sonidero", "icono.png"),
                Scene = () => new RecordScene(sonidero: true), Track = Track("sonidero", 60 / 84.0), Ready = "ya suena",
                Look = new()
                {
                    Ink = 0xF9EFE6, Paper = 0x211514, Accent = 0xE0695B, Line = 0x86645A, Selected = 0x4A261F, Go = (0xE37A6C, 0xD66154, 0x1B0B09), Radius = 3,
                    TitleFont = Pixel, TitleSize = 31, BodyFont = Pixel, BodySize = 18, Buttons = 0xF9EFE6,
                },
            },
        ],
        Page = new Rect(192, 252, 320, 314),
        Main = new Rect(606, 582, 130, 146),
        Centered = true,
        Buttons = new Point(614, 58),
        Outline = [new(110, 92), new(330, 36), new(580, 30), new(760, 30), new(760, 756), new(578, 756), .. WindowOutline.Arc(352, 406, 354, 50, 205, 40)],
        // The letters and the base move the window; the vinyl is for the hand.
        Drag = [new Rect(140, 108, 426, 78), new Rect(596, 100, 150, 130)],
        What = "Toca y mezcla la música que ya tienes.",
        Facts = [earlier is null ? ("Dónde", "sólo para tu usuario") : ("Reemplaza", $"tu curado {earlier.Version}"), ("Tu música", "no se mueve")],
        Details = isDemo
            ? [("Demostración", "Esta ventana sólo enseña cómo se instala curado: no escribe nada en tu equipo."), credits, terms]
            :
            [
                ("Qué cambia", "Se instala como paquete de Windows, sólo para tu usuario y sin administrador. Se quita desde Configuración, Aplicaciones; tu biblioteca y tus ajustes se quedan."),
                .. earlier is null ? Array.Empty<(string, string)>() :
                    [("El curado que ya tienes", $"Está la versión {earlier.Version}, del instalador anterior. Las dos usan la misma biblioteca. Cuando ésta quede instalada, quito la otra con su propio desinstalador: queda una sola.")],
                ("Si curado está abierto", "Espero a que lo cierres. Puede estar sonando y yo no lo corto."),
                ("Internet", "Instalar no usa internet y no se instala nada más."),
                credits, terms,
            ],
        // curado does not read the Setup's style: no Keep, and the question promises nothing.
        Question = "¿Con qué estilo lo instalamos?",
        Doing = "La aguja marca cuánto falta.",
    };
}
