using System.ComponentModel;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Slimmark.Core;

namespace Slimmark;

public partial class MainWindow : Window
{
    MainViewModel? model;
    ImageItem? shown;
    BitmapSource? original;
    BitmapSource? compressed;
    double split = 0.5;
    bool dragging;
    bool flipped;
    int loads;
    string note = "";

    public MainWindow()
    {
        InitializeComponent();
        DataContextChanged += (_, _) => Attach(DataContext as MainViewModel);
    }

    void Attach(MainViewModel? m)
    {
        model = m;
        if (m == null) return;
        m.PropertyChanged += Model_PropertyChanged;
        m.L.PropertyChanged += (_, _) => UpdateStats();
        ShowItem(m.Selected);
        Layout();
    }

    void Model_PropertyChanged(object? sender, PropertyChangedEventArgs e)
    {
        switch (e.PropertyName)
        {
            case nameof(MainViewModel.Selected):
                ShowItem(model?.Selected);
                break;
            case nameof(MainViewModel.CompareMode):
                Layout();
                break;
        }
    }

    // MARK: Which image is shown

    void ShowItem(ImageItem? item)
    {
        if (shown != item)
        {
            if (shown != null) shown.PropertyChanged -= Item_PropertyChanged;
            shown = item;
            if (shown != null) shown.PropertyChanged += Item_PropertyChanged;
            original = null;
            compressed = null;
        }
        Load();
    }

    void Item_PropertyChanged(object? sender, PropertyChangedEventArgs e)
    {
        if (e.PropertyName is nameof(ImageItem.Output) or nameof(ImageItem.Status)) Load();
    }

    /// <summary>Reads both pictures off the UI thread. HEIC and AVIF originals show their stand-in.</summary>
    void Load()
    {
        var item = shown;
        var ticket = ++loads;
        if (item == null)
        {
            Apply(ticket, null, null);
            return;
        }
        var originalPath = item.StandIn ?? item.Path;
        var outputPath = item.IsFinished ? item.Output : null;
        var needOriginal = original == null;
        var current = original;
        var work = model?.WorkDir ?? System.IO.Path.GetTempPath();
        Task.Run(() => (needOriginal ? Pictures.Load(originalPath) ?? Pictures.Preview(item.Path, work) : current, Pictures.Preview(outputPath, work)))
            .ContinueWith(t => Apply(ticket, t.Result.Item1, t.Result.Item2), TaskScheduler.FromCurrentSynchronizationContext());
    }

    void Apply(int ticket, BitmapSource? left, BitmapSource? right)
    {
        if (ticket != loads) return;
        original = left;
        compressed = right;
        OriginalImage.Source = left;
        CompressedImage.Source = right;
        SideOriginal.Source = left;
        SideCompressed.Source = right;
        Layout();
    }

    // MARK: Layout of the stage

    bool Actual => ActualButton.IsChecked == true;
    string Mode => model?.CompareMode ?? "split";

    void Layout()
    {
        if (model == null) return;
        var item = shown;
        var message = "";
        if (item == null) message = model.T("compare.pick");
        else if (item.IsBusy && compressed == null) message = model.T("compare.working");
        else if (item.IsError) message = item.ErrorText ?? model.T("status.error");
        else if (original == null && compressed == null)
            message = model.T("compare.noPreview", ("format", System.IO.Path.GetExtension(item.Path).TrimStart('.').ToUpperInvariant()));

        // AVIF results can't always be shown by Windows; say so instead of a blank half.
        var noCompressedPreview = item != null && item.IsFinished && compressed == null && original != null;
        var compressedMessage = noCompressedPreview
            ? model.T("compare.noPreview", ("format", (item!.Result?.Format ?? "").ToUpperInvariant()))
            : "";

        StageMessage.Text = message;
        StageMessage.Visibility = message.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
        var hasPictures = message.Length == 0;
        var side = Mode == "side";
        Scroller.Visibility = hasPictures && !side ? Visibility.Visible : Visibility.Collapsed;
        SideBySide.Visibility = hasPictures && side ? Visibility.Visible : Visibility.Collapsed;
        SideMessage.Text = compressedMessage;
        FitButton.IsEnabled = ActualButton.IsEnabled = !side;
        note = noCompressedPreview && !side ? compressedMessage : "";

        SizePair();
        Arrange();
        UpdateStats();
    }

    /// <summary>Both pictures get the original's size: fitted to the stage, or at 100%.</summary>
    void SizePair()
    {
        var picture = original ?? compressed;
        if (picture == null) return;
        var dpi = VisualTreeHelper.GetDpi(this);
        var w = picture.PixelWidth / dpi.DpiScaleX;
        var h = picture.PixelHeight / dpi.DpiScaleY;
        if (Actual)
        {
            Scroller.HorizontalScrollBarVisibility = ScrollBarVisibility.Auto;
            Scroller.VerticalScrollBarVisibility = ScrollBarVisibility.Auto;
        }
        else
        {
            Scroller.HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled;
            Scroller.VerticalScrollBarVisibility = ScrollBarVisibility.Disabled;
            var availableW = Math.Max(1, StageArea.ActualWidth - 4);
            var availableH = Math.Max(1, StageArea.ActualHeight - 4);
            var scale = Math.Min(1, Math.Min(availableW / w, availableH / h));
            w *= scale;
            h *= scale;
        }
        Pair.Width = w;
        Pair.Height = h;
    }

    /// <summary>Split shows the compressed picture right of the handle; flip shows one picture at a time.</summary>
    void Arrange()
    {
        var w = double.IsNaN(Pair.Width) ? 0 : Pair.Width;
        var h = double.IsNaN(Pair.Height) ? 0 : Pair.Height;
        var isSplit = Mode == "split";
        Pair.Cursor = isSplit ? Cursors.SizeWE : Cursors.Arrow;
        Handle.Visibility = isSplit && compressed != null ? Visibility.Visible : Visibility.Collapsed;
        LeftLabel.Visibility = isSplit ? Visibility.Visible : Visibility.Collapsed;

        if (isSplit)
        {
            OriginalImage.Visibility = Visibility.Visible;
            CompressedImage.Visibility = Visibility.Visible;
            CompressedImage.Clip = new RectangleGeometry(new Rect(w * split, 0, Math.Max(0, w * (1 - split)), h));
            HandleLine.Height = h;
            Canvas.SetLeft(HandleLine, w * split - 1);
            Canvas.SetLeft(HandleKnob, w * split - 15);
            Canvas.SetTop(HandleKnob, h / 2 - 15);
            RightLabelText.Text = model?.T("compare.compressed") ?? "";
            RightLabel.Visibility = compressed != null ? Visibility.Visible : Visibility.Collapsed;
        }
        else
        {
            var showOriginal = flipped || compressed == null;
            CompressedImage.Clip = null;
            OriginalImage.Visibility = showOriginal ? Visibility.Visible : Visibility.Collapsed;
            CompressedImage.Visibility = showOriginal ? Visibility.Collapsed : Visibility.Visible;
            RightLabel.Visibility = Visibility.Visible;
            RightLabelText.Text = model == null ? ""
                : showOriginal ? model.T("compare.original") : model.T("compare.compressed") + " · " + model.T("compare.flipHint");
        }
    }

    void Stage_SizeChanged(object sender, SizeChangedEventArgs e)
    {
        SizePair();
        Arrange();
    }

    void Zoom_Changed(object sender, RoutedEventArgs e)
    {
        if (!IsLoaded) return;
        SizePair();
        Arrange();
    }

    // MARK: Dragging the split, holding to flip

    void Pair_MouseDown(object sender, MouseButtonEventArgs e)
    {
        if (Mode == "split")
        {
            dragging = true;
            Pair.CaptureMouse();
            MoveSplit(e.GetPosition(Pair).X);
        }
        else if (Mode == "flip")
        {
            Flip(true);
            Pair.CaptureMouse();
        }
    }

    void Pair_MouseMove(object sender, MouseEventArgs e)
    {
        if (dragging) MoveSplit(e.GetPosition(Pair).X);
    }

    void Pair_MouseUp(object sender, MouseButtonEventArgs e)
    {
        dragging = false;
        Pair.ReleaseMouseCapture();
        if (Mode == "flip") Flip(false);
    }

    void MoveSplit(double x)
    {
        if (Pair.Width is double w && w > 0)
        {
            split = Math.Clamp(x / w, 0, 1);
            Arrange();
        }
    }

    void Flip(bool on)
    {
        if (flipped == on) return;
        flipped = on;
        Arrange();
    }

    static bool Typing => Keyboard.FocusedElement is TextBox;

    void Window_PreviewKeyDown(object sender, KeyEventArgs e)
    {
        if (model == null || Typing) return;
        if (e.Key == Key.Space && Mode == "flip" && model.HasItems)
        {
            Flip(true);
            e.Handled = true;
        }
        else if (e.Key == Key.V && Keyboard.Modifiers == ModifierKeys.Control)
        {
            model.Paste();
            e.Handled = true;
        }
    }

    void Window_PreviewKeyUp(object sender, KeyEventArgs e)
    {
        if (e.Key == Key.Space && flipped)
        {
            Flip(false);
            e.Handled = true;
        }
    }

    // MARK: The numbers under the stage

    void UpdateStats()
    {
        Stats.Children.Clear();
        // Without a compressed picture, the original shows alone with this note under it.
        WarningsText.Text = note;
        if (model == null || shown?.Result is not { Ok: true } r) return;

        void Pill(string text, bool brand = false)
        {
            var block = new TextBlock { Text = text, FontSize = 12, FontWeight = brand ? FontWeights.SemiBold : FontWeights.Normal };
            if (brand) block.Foreground = (Brush)FindResource("BrandPinkBrush");
            var border = new Border { Child = block, Margin = new Thickness(0, 0, 6, 6), Style = (Style)FindResource("Pill") };
            if (brand)
            {
                border.Background = (Brush)FindResource("BrandSoftBrush");
                border.BorderThickness = new Thickness(0);
            }
            Stats.Children.Add(border);
        }

        var o = r.OriginalBytes ?? shown.Bytes;
        var n = r.OutputBytes ?? 0;
        Pill(model.T("stats.size", ("original", Formatting.Bytes(o)), ("output", Formatting.Bytes(n))));
        if (r.KeptOriginal) Pill(model.T("status.kept"), true);
        else Pill(Formatting.Percent(o, n), true);
        if (r.Width is int w && r.Height is int h) Pill(model.T("stats.dimensions", ("width", w.ToString("N0")), ("height", h.ToString("N0"))));
        if (r.Format != null) Pill(r.Format.ToUpperInvariant());
        if (r.Quality is int q) Pill(model.T("stats.quality", ("value", q.ToString())));
        if (r.ScoreLabel != null) Pill(model.T("stats.score", ("label", model.T("score." + r.ScoreLabel))));
        var warnings = model.Warnings(r);
        if (note.Length > 0) warnings.Add(note);
        WarningsText.Text = string.Join(" ", warnings);
    }

    // MARK: Adding images

    void Window_DragOver(object sender, DragEventArgs e)
    {
        e.Effects = e.Data.GetDataPresent(DataFormats.FileDrop) ? DragDropEffects.Copy : DragDropEffects.None;
        e.Handled = true;
    }

    void Window_Drop(object sender, DragEventArgs e)
    {
        if (e.Data.GetData(DataFormats.FileDrop) is string[] paths) model?.Add(paths);
    }

    void DropZone_Click(object sender, MouseButtonEventArgs e)
    {
        if (e.OriginalSource is DependencyObject d && FindParent<Button>(d) != null) return;
        model?.ChooseFiles();
    }

    void Queue_KeyDown(object sender, KeyEventArgs e)
    {
        if (e.Key == Key.Delete && model != null)
        {
            model.Remove(Queue.SelectedItems.Cast<ImageItem>().ToList());
            e.Handled = true;
        }
    }

    static T? FindParent<T>(DependencyObject? d) where T : DependencyObject
    {
        while (d != null)
        {
            if (d is T t) return t;
            d = VisualTreeHelper.GetParent(d);
        }
        return null;
    }
}
