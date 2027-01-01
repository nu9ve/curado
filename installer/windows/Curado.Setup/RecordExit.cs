using System.Numerics;
using Microsoft.Graphics.Canvas;
using Microsoft.Graphics.Canvas.Effects;
using Microsoft.Graphics.Canvas.Geometry;
using Nu9ve.Stage;
using Windows.Foundation;

namespace Curado.Setup;

sealed partial class RecordScene
{
    // Same six-unit screen and deterministic spiral as the Mac. No per-frame random numbers.
    const int DotSize = 6, Columns = 127, Rows = 129;
    readonly record struct Fleck(double X, double Y, double Release, double Dx, double Dy, double Spin, double Life, bool Bright);

    static class Pattern
    {
        public static readonly double[] Break = new double[Columns * Rows];
        public static readonly List<Fleck> Dust = [];

        static Pattern()
        {
            int[] bayer = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
            uint seed = 491;
            double Next() => (seed = unchecked(seed * 1664525 + 1013904223)) / 4294967296.0;
            for (var row = 0; row < Rows; row++)
                for (var col = 0; col < Columns; col++)
                {
                    double x = col * DotSize + 3, y = row * DotSize + 3, u = x - X, v = y - Y;
                    var r = Math.Max(1, Math.Sqrt(u * u + v * v));
                    var screen = bayer[row % 4 * 4 + col % 4] / 16.0;
                    var wave = 0.04 * Math.Sin(Math.Atan2(v, u) * 3 - r * 0.022);
                    var release = 0.04 + 0.60 * Math.Min(r / 410, 1) + 0.28 * screen + wave + 0.04 * Next();
                    Break[row * Columns + col] = release;
                    bool deck = x is >= 605 and <= 735 && y is >= 584 and <= 706;
                    bool type = x is >= 155 and <= 544 && y is >= 93 and <= 148;
                    if (r >= Radius && !deck && !type) continue;
                    if (Next() >= (r > Label - 8 || type || deck ? 0.35 : 0.075)) continue;
                    double radial = 15 + Next() * 78, tangent = 22 + Next() * 98;
                    Dust.Add(new(x, y, release, (u * radial - v * tangent) / r, (v * radial + u * tangent) / r,
                        Next() * 40 - 20, 0.36 + Next() * 0.58, Next() > 0.76));
                }
        }
    }

    public static void Depart(CanvasDrawingSession session, StageDeparture exit)
    {
        // The accent lands 830 ms into both takes. The last flecks follow the actual decay.
        var hit = Math.Min(0.83, exit.Duration * 0.32);
        var rise = Math.Clamp(exit.Seconds / Math.Max(hit, 0.01), 0, 1);
        var phase = Math.Clamp((exit.Seconds - hit) / Math.Max(0.01, exit.Duration - hit), 0, 1);
        var wave = phase / 0.60;
        var look = exit.Style.Look;
        var old = session.Transform;
        var scale = 1 - 0.022 * rise * rise + 0.026 * Math.Min(1, phase * 10);
        session.Transform = Matrix3x2.CreateScale((float)scale, new Vector2(380, 385)) * old;

        if (wave <= 0) session.DrawImage(exit.Window);
        else if (wave < 1)
        {
            // One source slice per horizontal run of surviving pixels.
            for (int row = 0; row < Rows; row++)
                for (int col = 0; col < Columns; col++)
                {
                    if (Pattern.Break[row * Columns + col] <= wave) continue;
                    int start = col * DotSize, y = row * DotSize;
                    while (col < Columns && Pattern.Break[row * Columns + col] > wave) col++;
                    var run = new Rect(start, y, Math.Min(exit.Place.Width, col * DotSize) - start, Math.Min(DotSize, exit.Place.Height - y));
                    session.DrawImage(exit.Window, run, run, 1, CanvasImageInterpolation.NearestNeighbor);
                }
        }

        if (wave < 1)
        {
            var flash = 0.045 * rise * rise + 0.12 * Math.Exp(-Math.Abs(exit.Seconds - hit) * 14);
            using var light = new ColorSourceEffect { Color = Rgb(0xFFFFFF) };
            session.DrawImage(light, exit.Place, exit.Place, (float)flash, CanvasImageInterpolation.NearestNeighbor, CanvasComposite.SourceAtop);
        }
        if (phase < 1.0 / 6)
        {
            using var dash = new CanvasStrokeStyle { CustomDashStyle = [1, 2], DashOffset = (float)(-rise * 95 / 3) };
            for (var i = 0; i < 3; i++)
                session.DrawCircle((float)X, (float)Y, (float)(305 - 61 * rise + i * 9),
                    Rgb(i == 0 ? look.Ink : look.Accent, (0.5 - i * 0.11) * rise * (1 - phase * 6)), 3, dash);
        }
        if (wave > 0)
        {
            var highlight = exit.Style.Id == "sonidero" ? 0xFFBE66u : 0xAC8BFFu;
            foreach (var dot in Pattern.Dust)
            {
                var age = (wave - dot.Release) / dot.Life;
                if (age < 0 || age >= 1) continue;
                var t = age * (2 - age);
                var x = dot.X + dot.Dx * t + dot.Spin * age * age;
                var y = dot.Y + dot.Dy * t - 65 * age * age;
                var size = age < 0.15 ? 6 : age < 0.58 ? 3 : 1.5;
                var color = age < 0.09 || dot.Bright ? look.Ink : dot.Spin > 0 ? look.Accent : highlight;
                session.FillRectangle(new Rect(Math.Round(x / 1.5) * 1.5, Math.Round(y / 1.5) * 1.5, size, size), Rgb(color, (1 - phase) * 3));
            }
        }
        session.Transform = old;
    }
}
