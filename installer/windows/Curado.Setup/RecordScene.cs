using System.Numerics;
using System.Runtime.InteropServices;
using Microsoft.Graphics.Canvas;
using Microsoft.Graphics.Canvas.Effects;
using Microsoft.Graphics.Canvas.Geometry;
using Nu9ve.Stage;
using Windows.Foundation;
using Windows.Graphics.DirectX;
using Windows.UI;

namespace Curado.Setup;

/// <summary>
/// The turntable in one screen of dots three units wide: record, letters, base and dust. Its lights follow
/// <see cref="StageFrame.Drive"/>: in the welcome the record takes over a minute per turn and its legend can be read; it
/// gains speed with the install and ends at 33⅓. A hand can stop it and scratch it (<see cref="Record"/>).
/// </summary>
sealed partial class RecordScene(bool sonidero) : StageScene
{
    const int Cell = 3, Wide = 254, High = 257, Count = Wide * High;
    const double X = 352, Y = 406, Radius = 318, Label = 236, Wax = 264;
    enum Zone : byte { Air, Disc, Wax, Label, Base, Face, Block, Edge }

    static readonly Dictionary<char, string[]> glyphs = new()
    {
        ['c'] = ["..#######..", ".#########.", "####...####", "###.....###", "###........", "###........", "###........", "###........", "###.....###", "####...####", ".#########.", "..#######.."],
        ['u'] = ["###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "####...####", ".##########", "..#####.###"],
        ['r'] = ["###..#####.", "###.#######", "#######.###", "#####...###", "####.......", "###........", "###........", "###........", "###........", "###........", "###........", "###........"],
        ['a'] = ["..#######..", ".#########.", "###.....###", "........###", "..#########", ".##########", "####....###", "###.....###", "###.....###", "####...####", ".##########", "..#####.###"],
        ['d'] = ["........###", "........###", "........###", "........###", "........###", "........###", "..#####.###", ".##########", "####...####", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "####...####", ".##########", "..#####.###"],
        ['o'] = ["..#######..", ".#########.", "####...####", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "###.....###", "####...####", ".#########.", "..#######.."],
    };

    // Everything that does not change between frames, once per process.
    static readonly Zone[] zone = new Zone[Count];
    static readonly float[] radius = new float[Count], angle = new float[Count], depth = new float[Count], face = new float[Count], fall = new float[Count], speed = new float[Count], threshold = new float[Count], away = new float[Count];
    static readonly int[] lane = new int[Count];
    static readonly float[] groove = new float[48 * 256], chance = new float[65536];

    readonly byte[] bytes = new byte[Count * 4];
    CanvasBitmap? screen, legend;
    CanvasStrokeStyle? round;
    CanvasGeometry? engraving;

    // Clip the rotating legend to the exposed wax, keeping the raised logo in front of it.
    static CanvasGeometry Engraving(CanvasDevice device)
    {
        using var path = new CanvasPathBuilder(device);
        for (int row = 0; row < High; row++)
            for (int x = 0; x < Wide; x++)
            {
                if (zone[row * Wide + x] != Zone.Wax) continue;
                int start = x * Cell, y = row * Cell;
                while (x < Wide && zone[row * Wide + x] == Zone.Wax) x++;
                path.BeginFigure(start, y);
                path.AddLine(x * Cell, y);
                path.AddLine(x * Cell, y + Cell);
                path.AddLine(start, y + Cell);
                path.EndFigure(CanvasFigureLoop.Closed);
            }
        return CanvasGeometry.CreatePath(path);
    }
    double dust, sparkle, arm, sweep;

    static float Hash(double a, double b)
    {
        var s = Math.Sin(a * 127.1 + b * 311.7) * 43758.5453;
        return (float)(s - Math.Floor(s));
    }

    static RecordScene()
    {
        int[] bayer = [0, 32, 8, 40, 2, 34, 10, 42, 48, 16, 56, 24, 50, 18, 58, 26, 12, 44, 4, 36, 14, 46, 6, 38, 60, 28, 52, 20, 62, 30, 54, 22, 3, 35, 11, 43, 1, 33, 9, 41, 51, 19, 59, 27, 49, 17, 57, 25, 15, 47, 7, 39, 13, 45, 5, 37, 63, 31, 55, 23, 61, 29, 53, 21];
        static bool Inside(double x, double y, double left, double top, double width, double height, double corner)
        {
            double dx = Math.Max(Math.Max(left + corner - x, x - (left + width - corner)), 0), dy = Math.Max(Math.Max(top + corner - y, y - (top + height - corner)), 0);
            return dx * dx + dy * dy <= corner * corner;
        }
        for (int y = 0, i = 0; y < High; y++)
            for (var x = 0; x < Wide; x++, i++)
            {
                double px = (x + 0.5) * Cell, py = (y + 0.5) * Cell, dx = px - X, dy = py - Y, r = Math.Sqrt(dx * dx + dy * dy);
                radius[i] = (float)r;
                angle[i] = (float)(Math.Atan2(dy, dx) / Math.Tau + 0.5);
                threshold[i] = (bayer[(y & 7) * 8 + (x & 7)] + 0.5f) / 64;
                zone[i] = r < Label ? Zone.Label : r < Wax ? Zone.Wax : r < Radius ? Zone.Disc : Inside(px, py, 590, 44, 162, 206, 24) || Inside(px, py, 590, 566, 162, 178, 24) ? Zone.Base : Zone.Air;
            }
        int foot = (int)Math.Round((Y - Label - 13) / Cell), left = (int)Math.Round((X - 213) / Cell);
        var letter = new bool[Count];
        foreach (var (ch, j) in "curado".Select((ch, j) => (ch, j)))
        {
            var rows = glyphs[ch];
            for (var a = 0; a < rows.Length; a++)
                for (var b = 0; b < rows[a].Length; b++)
                    if (rows[a][b] == '#')
                        for (var k = 0; k < 4; k++)
                        {
                            int x = left + j * 24 + b * 2 + (k & 1), y = foot + (a - rows.Length) * 2 + (k >> 1);
                            letter[y * Wide + x] = true;
                            face[y * Wide + x] = (y - foot) / 24f + 1;
                        }
        }
        for (var y = 6; y < High - 3; y++)
            for (var x = 6; x < Wide - 3; x++)
            {
                var i = y * Wide + x;
                if (letter[i]) continue;
                for (var d = 1; d <= 6; d++)
                    if (letter[i - d * Wide - d]) { zone[i] = Zone.Block; depth[i] = d / 6f; break; }
            }
        var solid = Enumerable.Range(0, Count).Select(i => letter[i] || zone[i] == Zone.Block).ToArray();
        for (var y = 3; y < High - 3; y++)
            for (var x = 3; x < Wide - 3; x++)
            {
                var i = y * Wide + x;
                if (solid[i]) continue;
                for (var a = -2; a <= 2; a++)
                    for (var b = -2; b <= 2; b++)
                        if (a * a + b * b < 7 && solid[i + a * Wide + b]) zone[i] = Zone.Edge;
            }
        for (var i = 0; i < Count; i++) if (letter[i]) zone[i] = Zone.Face;

        // Distance to the edge of the whole silhouette: dust leaves the record and the letters alike.
        Array.Fill(away, 99);
        var queue = new Queue<int>();
        for (var i = 0; i < Count; i++) if (zone[i] is not Zone.Air and not Zone.Base) { away[i] = 0; queue.Enqueue(i); }
        while (queue.TryDequeue(out var i))
        {
            if (away[i] > 30) continue;
            int x = i % Wide, y = i / Wide;
            for (var a = -1; a <= 1; a++)
                for (var b = -1; b <= 1; b++)
                {
                    if ((a == 0 && b == 0) || x + b < 0 || x + b >= Wide || y + a < 0 || y + a >= High) continue;
                    int j = i + a * Wide + b;
                    var next = away[i] + (a != 0 && b != 0 ? 1.4f : 1);
                    if (away[j] > next) { away[j] = next; queue.Enqueue(j); }
                }
        }
        for (var i = 0; i < groove.Length; i++) groove[i] = Hash(i >> 8, (i & 255) >> 1);
        for (var i = 0; i < chance.Length; i++) chance[i] = Hash(i & 255, i >> 8);
        for (var i = 0; i < Count; i++)
        {
            if (zone[i] != Zone.Air || away[i] >= 30) continue;
            lane[i] = (int)(angle[i] * 900);
            speed[i] = 2 + 5 * chance[lane[i] * 7 & 65535];
            fall[i] = (float)Math.Exp(-away[i] / 7) * (((i % Wide ^ i / Wide) & 1) != 0 ? 0.35f : 1);
        }
    }

    public override async Task LoadAsync(CanvasDevice device, double scale)
    {
        Dispose();
        engraving = Engraving(device);
        legend = await CanvasBitmap.LoadAsync(device, Path.Combine(AppContext.BaseDirectory, "Assets", "leyenda.png"), 96);
        round = new() { StartCap = CanvasCapStyle.Round, EndCap = CanvasCapStyle.Round, LineJoin = CanvasLineJoin.Round };
        screen = CanvasBitmap.CreateFromBytes(device, new byte[Count * 4], Wide, High, DirectXPixelFormat.B8G8R8A8UIntNormalized, 96, CanvasAlphaMode.Premultiplied);
    }

    /// <summary>The vinyl around the label. 33⅓ rpm is 0.555 turns per second: only at the end.</summary>
    public override StageRecord? Record { get; } = new(X, Y, Inner: Label, Outer: Radius,
        Speed: progress => 0.012 + (100 / 180.0 - 0.012) * progress) { FollowsProgress = true };

    public override void Draw(CanvasDrawingSession session, StageFrame frame)
    {
        if (screen is null || legend is null) return;
        dust += frame.Delta * (0.16 + 0.95 * frame.Drive);
        sparkle += frame.Delta * (1.6 + 7.5 * frame.Drive);
        sweep += frame.Delta * (0.09 + 0.30 * frame.Drive);
        var goal = frame.Step switch { StageStep.Done => 20.0, StageStep.Installing => 8 + 12 * frame.Progress, _ => 0 };
        arm = StagePace.Ease(arm, goal, frame.Delta <= 0 ? 10 : frame.Delta, 0.45);

        Dots(frame);
        screen.SetPixelBytes(bytes);
        session.DrawImage(screen, new Rect(0, 0, Wide * Cell, High * Cell), screen.Bounds, 1, CanvasImageInterpolation.NearestNeighbor);
        Legend(session, frame);
        Arm(session, frame);
    }

    void Dots(StageFrame frame)
    {
        uint P(uint modern, uint old) => 0xFF000000 | (sonidero ? old : modern);
        uint accent = P(0xFF5D93, 0xD66154), high = P(0xFFF0F6, 0xFFD9B0), back = P(0x170817, 0x170D0C), label = P(0x260D26, 0x211514), dark = P(0x0C030D, 0x0B0605), wood = P(0x3A1440, 0x3A2019), block = P(0x8F6BFF, 0xD66154);
        double light = 0.11 + 0.012 * Math.Sin(dust * 2.2), played = Radius - 12 - frame.Progress * (Radius - Wax - 16), beat = frame.Beat * (0.25 + 0.75 * frame.Drive);
        var spark = (int)sparkle;
        var pixels = MemoryMarshal.Cast<byte, uint>(bytes.AsSpan());
        var amount = 0.30 + (0.8 * frame.Level + 0.3 * beat) * (0.35 + 0.65 * frame.Drive) + 0.35 * frame.Drive;
        for (var i = 0; i < Count; i++)
        {
            float th = threshold[i];
            uint c = 0;
            switch (zone[i])
            {
                case Zone.Disc:
                {
                    double r = radius[i], s = angle[i];
                    var ring = (int)((r - Wax) / Cell);
                    var d = Math.Abs(((s - light) * 2 % 1 + 1.5) % 1 - 0.5);
                    var shine = Math.Max(0, 1 - d * 5.5);
                    var grain = groove[(ring >> 1) % 48 * 256 + ((int)Math.Floor((s - frame.Turn) * 256) & 255)];
                    var level = ring % 9 == 0 ? 0.02 : 0.05 + shine * shine * 0.72 + grain * grain * (0.2 + 0.55 * frame.Bands[Math.Min(15, ring * 15 / 18)]) + (frame.Progress > 0 && r > played ? 0.3 : 0) + (r > Radius - 6 ? 0.6 : 0);
                    c = level > th ? level > 0.72 && th < level - 0.62 ? high : accent : back;
                    break;
                }
                case Zone.Wax: c = back; break;
                case Zone.Label:
                {
                    double r = radius[i];
                    c = (r > Label - 5 ? 0.8 : (r - 214) / 120 * (0.55 + 0.5 * beat)) > th ? accent : label;
                    break;
                }
                case Zone.Base:
                    c = 0.16 + 0.22 * (1 - i / Wide / (double)High) + (radius[i] < Radius + 12 ? -0.3 : 0) > th ? wood : dark;
                    break;
                case Zone.Face:
                {
                    var q = ((i % Wide + i / Wide * 0.6) / 90 - sweep) % 2.4;
                    var shine = Math.Max(0, 1 - Math.Abs((q < 0 ? q + 2.4 : q) - 0.5) * 5);
                    c = face[i] * 0.95 - 0.22 - shine * 0.7 - 0.15 * beat > th ? accent : high;
                    break;
                }
                case Zone.Block: c = 1 - depth[i] * 0.62 > th ? block : dark; break;
                case Zone.Edge: c = dark; break;
                default:
                    // The dust: it leaves the edge and comes apart.
                    if (fall[i] > 0 && chance[(lane[i] * 263 + (int)Math.Floor(away[i] - dust * speed[i]) * 7919) & 65535] < fall[i] * amount)
                        c = chance[(i * 31 + spark * 4093) & 65535] > 0.86 ? high : accent;
                    break;
            }
            pixels[i] = c;
        }
    }

    /// <summary>The engraving, on the dead wax outside the label, turns with the record.</summary>
    void Legend(CanvasDrawingSession session, StageFrame frame)
    {
        using var clip = session.CreateLayer(1, engraving!);
        var before = session.Transform;
        session.Transform = Matrix3x2.CreateRotation((float)(frame.Turn * Math.Tau)) * Matrix3x2.CreateTranslation((float)X, (float)Y) * before;
        using var tint = new ColorMatrixEffect { Source = legend, ColorMatrix = sonidero ? new Matrix5x4 { M11 = 1, M22 = 0.85f, M33 = 0.69f, M44 = 1 } : new Matrix5x4 { M11 = 1, M22 = 0.94f, M33 = 0.96f, M44 = 1 } };
        session.DrawImage(tint, new Rect(-274, -274, 548, 548), legend!.Bounds, 0.9f, CanvasImageInterpolation.HighQualityCubic);
        session.Transform = before;
    }

    /// <summary>The arm: it rests outside, drops on the groove when installing and moves in with the progress.</summary>
    void Arm(CanvasDrawingSession session, StageFrame frame)
    {
        const float PivotX = 690, PivotY = 156;
        var before = session.Transform;
        var tremble = arm > 5 ? 0.22 * Math.Sin(frame.Time * 9) * frame.Level : 0;
        var turned = Matrix3x2.CreateRotation((float)((arm + tremble) * Math.PI / 180));
        uint metal = sonidero ? 0xCFC4B8u : 0xD9D3EAu, ink = 0x0A0607;
        void Tube(float width, Color color, float dx = 0)
        {
            using var path = new CanvasPathBuilder(session);
            path.BeginFigure(dx, 0);
            path.AddLine(16 + dx, 280);
            path.AddLine(-14 + dx, 356);
            path.EndFigure(CanvasFigureLoop.Open);
            using var tube = CanvasGeometry.CreatePath(path);
            session.DrawGeometry(tube, color, width, round);
        }
        session.Transform = turned * Matrix3x2.CreateTranslation(PivotX + 9, PivotY + 11) * before;
        Tube(13, Rgb(0, 0.4));
        session.Transform = turned * Matrix3x2.CreateTranslation(PivotX, PivotY) * before;
        session.FillRoundedRectangle(-15, -54, 30, 38, 6, 6, Rgb(ink));
        session.FillRoundedRectangle(-12, -51, 24, 32, 4, 4, Rgb(0x6D6460));
        session.FillRectangle(-8, -51, 4, 32, Rgb(0xFFFFFF, 0.25));
        Tube(15, Rgb(ink));
        Tube(9.5f, Rgb(sonidero ? 0x8F8377u : 0x9088A8u));
        Tube(6.5f, Rgb(metal), -1);
        Tube(2, Rgb(0xFFFFFF), -2.4f);
        session.Transform = Matrix3x2.CreateRotation(0.38f) * Matrix3x2.CreateTranslation(-14, 356) * session.Transform;
        session.FillRoundedRectangle(-17, -10, 34, 54, 6, 6, Rgb(ink));
        session.FillRoundedRectangle(-12, -5, 24, 44, 4, 4, Rgb(sonidero ? 0xD66154u : 0xFF5D93u));
        session.FillRectangle(-12, -1, 5, 36, Rgb(0xFFFFFF, 0.22));
        session.FillRectangle(-7, 4, 14, 4, Rgb(sonidero ? 0xFFD9B0u : 0xFFF0F6u));
        session.FillRectangle(-7, 12, 14, 4, Rgb(sonidero ? 0xFFD9B0u : 0xFFF0F6u));
        session.Transform = before;
        foreach (var (r, color) in new[] { (33f, ink), (28f, sonidero ? 0x3A2019u : 0x3A1440u), (17f, ink), (13f, metal) }) session.FillCircle(PivotX, PivotY, r, Rgb(color));
        session.FillCircle(PivotX - 4, PivotY - 5, 4, Rgb(0xFFFFFF));
    }

    public override void Dispose()
    {
        screen?.Dispose();
        engraving?.Dispose();
        legend?.Dispose();
        round?.Dispose();
        screen = null;
    }
}
