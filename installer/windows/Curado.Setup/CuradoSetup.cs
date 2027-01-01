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

    const string Terms = "visualstudio.microsoft.com/license-terms/vs2022-cruntime";

    /// <param name="isDemo">Without a package: it installs nothing, and says so.</param>
    public static StageSpec Spec(bool isDemo)
    {
        // Stage keeps the original scene and callbacks, including the check for a running app.
        var language = StageLanguages.Shown;
        string Say(string es, string en) => language.Say(es, en);
        var earlier = isDemo ? null : InstalledCurado.Earlier();
        StageSpec Page(StageLanguage next)
        {
            language = next;
            var credits = (Say("Atribuciones", "Credits"),
                Say("Windows App SDK, .NET y Win2D (MIT, Microsoft) · Jersey 15 (OFL 1.1) · las bibliotecas de curado, con sus licencias en la carpeta licenses. Dibujos y música de curado.",
                "Windows App SDK, .NET and Win2D (MIT, Microsoft) · Jersey 15 (OFL 1.1) · curado libraries and their licenses in the licenses folder. Art and music by curado."));
            var terms = (Say("Términos", "Terms"),
                Say($"Lleva partes del runtime de Visual C++ de Microsoft. Al instalar aceptas sus términos ({Terms}). También van con curado, en licenses\\THIRD-PARTY.txt.",
                $"Includes parts of the Microsoft Visual C++ runtime. By installing you agree to its terms ({Terms}). They also ship with curado in licenses\\THIRD-PARTY.txt."));
            return new()
            {
                Language = next,
                Departure = RecordScene.Depart,
                Voice = new("curado", DataFolder: "%APPDATA%\\studio.curado.player"),
                Identity = Identity,
                Check = () => InstalledCurado.Lacks(language),
                Before = _ => InstalledCurado.Wait(language),
                After = () => InstalledCurado.Left(language),
                Styles =
                [
                    new()
                    {
                        Id = "curado", Label = Say("Moderno", "Modern"), AppName = "curado", Icon = Icon("curado", "bender"), Picture = Asset("curado", "icono.png"),
                        Scene = () => new RecordScene(sonidero: false), Track = Track("curado", 60 / 102.0), Open = Say("Abrir curado", "Open curado"), Ready = Say("ya suena", "is playing"),
                        Look = new()
                        {
                            Ink = 0xFFEAF2, Paper = 0x260D26, Accent = 0xFF6F9A, Line = 0x8C4478, Selected = 0x4D1B46, Go = (0xFF8DB2, 0xFF5D93, 0x2A0716), Radius = 14,
                            TitleFont = Pixel, TitleSize = 31, BodySize = 13.5, Buttons = 0xFFEAF2,
                        },
                    },
                    new()
                    {
                        Id = "sonidero", Label = "Sonidero", AppName = "curado", Icon = Icon("sonidero", "original"), Picture = Asset("sonidero", "icono.png"),
                        Scene = () => new RecordScene(sonidero: true), Track = Track("sonidero", 60 / 84.0), Open = Say("Abrir curado", "Open curado"), Ready = Say("ya suena", "is playing"),
                        Look = new()
                        {
                            Ink = 0xF9EFE6, Paper = 0x211514, Accent = 0xE0695B, Line = 0x86645A, Selected = 0x4A261F, Go = (0xE37A6C, 0xD66154, 0x1B0B09), Radius = 3,
                            TitleFont = Pixel, TitleSize = 31, BodyFont = Pixel, BodySize = 18, Buttons = 0xF9EFE6,
                        },
                    },
                ],
                Page = new Rect(192, 252, 320, 308),
                Main = new Rect(606, 625, 130, 106),
                Centered = true,
                Buttons = new Point(614, 58),
                Outline = [new(110, 92), new(330, 36), new(580, 30), new(760, 30), new(760, 756), new(578, 756), .. WindowOutline.Arc(352, 406, 354, 50, 205, 40)],
                // The letters and the base move the window; the vinyl is for the hand.
                Drag = [new Rect(140, 108, 426, 78), new Rect(596, 100, 150, 130)],
                What = Say("Toca y mezcla la música que ya tienes.", "Play and mix the music you already have."),
                Facts =
                [
                    earlier is null ? (Say("Dónde", "Where"), Say("Sólo para tu usuario", "Just for you"))
                        : (Say("Reemplaza", "Replaces"), Say($"tu curado {earlier.Version}", $"your curado {earlier.Version}")),
                    (Say("Tu música", "Your music"), Say("No se mueve", "It stays where it is")),
                ],
                Question = Say("¿Con qué estilo lo instalamos?", "Which style do we install it in?"),
                Doing = Say("La aguja marca cuánto falta.", "The needle shows how much is left."),
                Details = isDemo
                    ? [(Say("Demostración", "Demo"), Say("Esta ventana sólo enseña cómo se instala curado. No escribe nada en tu equipo.",
                        "This window shows how to install curado. It writes nothing to your PC.")), credits, terms]
                    :
                [
                    (Say("Qué cambia", "What changes"), Say("Se instala como paquete de Windows, sólo para tu usuario. Se quita desde Configuración, Aplicaciones. Tu biblioteca y tus ajustes se quedan.",
                        "Windows installs the package just for you. Remove it in Settings, Apps. You keep your library and settings.")),
                    .. earlier is null ? Array.Empty<(string, string)>() :
                        [(Say("El curado que ya tienes", "Your copy of curado"), Say(
                            $"Está la versión {earlier.Version}, del instalador anterior. Las dos usan la misma biblioteca. Cuando ésta quede instalada, quito la otra con su propio desinstalador.",
                            $"Version {earlier.Version} came from the previous installer. Both use the same library. Once this version is installed, I’ll remove the old one with its own uninstaller."))],
                    (Say("Si curado está abierto", "If curado is open"), Say("Espero a que lo cierres. Puede estar sonando y yo no lo corto.",
                        "It may be playing, so I’ll wait until you quit it.")),
                    ("Internet", Say("Instalar no usa internet y no se instala nada más.", "Installation is offline and installs nothing else.")),
                    credits, terms,
                ],
            };
        }
        return Page(language) with { LanguagePicker = (new Point(652, 586), Page) };
    }
}
