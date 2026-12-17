using System.Text;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Threading;

namespace Slimmark;

/// <summary>`Slimmark.exe --screenshots &lt;folder&gt; &lt;samples&gt;`: adds copies of the sample pictures, waits for them
/// to compress, saves a PNG of the window for each view, then quits. The GitHub build runs this to make the
/// README pictures.</summary>
public static class Screenshots
{
    public static async Task<int> Run(MainViewModel model, MainWindow window, string folder, string samples)
    {
        Directory.CreateDirectory(folder);
        var log = new StringBuilder();
        void Note(string s) { log.AppendLine(s); File.WriteAllText(Path.Combine(folder, "screenshots.log"), log.ToString()); }
        var work = Path.Combine(Path.GetTempPath(), "Slimmark samples");
        try
        {
            window.Width = 1440;
            window.Height = 900;
            window.Left = 20;
            window.Top = 20;
            model.Language = "en";
            model.CompareMode = "split";
            model.Location = "same";
            model.RevealAfterSave = false;
            model.ResetCommand.Execute(null);
            model.ShowSettings = true;
            Theme(false);

            await Settle(window);
            Save(window, Path.Combine(folder, "windows-empty.png"), false);
            Note("Saved windows-empty.png");

            if (Directory.Exists(work)) Directory.Delete(work, true);
            Directory.CreateDirectory(work);
            var copies = new List<string>();
            foreach (var file in Directory.GetFiles(samples))
            {
                var copy = Path.Combine(work, Path.GetFileName(file));
                File.Copy(file, copy);
                copies.Add(copy);
            }
            Note($"Samples: {copies.Count}");
            model.Add(copies);
            await WaitForWork(model, Note);

            void Select(string name) => model.Selected = model.Items.FirstOrDefault(i => i.Name.StartsWith(name, StringComparison.Ordinal));

            async Task Shot(string file, bool dark)
            {
                await Settle(window, 2000);
                Save(window, Path.Combine(folder, file), dark);
                Note("Saved " + file);
            }

            Select("Sunrise");
            await Shot("windows-split.png", false);

            model.CompareMode = "side";
            Select("City");
            await Shot("windows-side-by-side.png", false);

            model.CompareMode = "split";
            Select("Lake");
            Theme(true);
            await Shot("windows-dark.png", true);

            Select("Team logo");
            await Shot("windows-png.png", true);

            model.Language = "ta";
            Select("Sunrise");
            await Shot("windows-tamil.png", true);
            model.Language = "en";
            Theme(false);

            // WebP for everything, then save: the banner shows what was saved.
            model.Format = "webp";
            await Task.Delay(1000);
            await WaitForWork(model, Note);
            Select("Dashboard");
            await Shot("windows-webp.png", false);
            model.SaveAll();
            await Shot("windows-saved.png", false);

            Note("Done");
            return 0;
        }
        catch (Exception e)
        {
            Note("Failed: " + e);
            return 1;
        }
        finally
        {
            try { Directory.Delete(work, true); } catch { }
        }
    }

    static void Theme(bool dark) => Application.Current.ThemeMode = dark ? ThemeMode.Dark : ThemeMode.Light;

    static async Task WaitForWork(MainViewModel model, Action<string> note)
    {
        for (var i = 0; i < 480 && model.BusyCount > 0; i++) await Task.Delay(500);
        var errors = model.Items.Where(i => i.IsError).Select(i => $"{i.Name}: {i.ErrorText}").ToList();
        note($"Finished {model.Items.Count(i => i.IsFinished)} of {model.Items.Count}" + (errors.Count == 0 ? "" : "; errors: " + string.Join("; ", errors)));
    }

    static async Task Settle(Window window, int wait = 800)
    {
        window.UpdateLayout();
        await Task.Delay(wait);
        await window.Dispatcher.InvokeAsync(() => { }, DispatcherPriority.ApplicationIdle);
    }

    static void Save(Window window, string file, bool dark)
    {
        var root = (FrameworkElement)window.Content;
        var dpi = VisualTreeHelper.GetDpi(window);
        int w = (int)Math.Ceiling(root.ActualWidth * dpi.DpiScaleX), h = (int)Math.Ceiling(root.ActualHeight * dpi.DpiScaleY);
        var visual = new DrawingVisual();
        using (var dc = visual.RenderOpen())
        {
            var size = new Rect(0, 0, root.ActualWidth, root.ActualHeight);
            dc.DrawRectangle(new SolidColorBrush(dark ? Color.FromRgb(0x20, 0x20, 0x20) : Color.FromRgb(0xF3, 0xF3, 0xF3)), null, size);
            dc.DrawRectangle(new VisualBrush(root) { Stretch = Stretch.None, AlignmentX = AlignmentX.Left, AlignmentY = AlignmentY.Top }, null, size);
        }
        var bitmap = new RenderTargetBitmap(w, h, 96 * dpi.DpiScaleX, 96 * dpi.DpiScaleY, PixelFormats.Pbgra32);
        bitmap.Render(visual);
        var png = new PngBitmapEncoder();
        png.Frames.Add(BitmapFrame.Create(bitmap));
        using var stream = File.Create(file);
        png.Save(stream);
    }
}
