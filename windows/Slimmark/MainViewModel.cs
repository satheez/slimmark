using System.Collections.ObjectModel;
using System.Collections.Specialized;
using System.Globalization;
using System.Windows;
using System.Windows.Input;
using System.Windows.Media.Imaging;
using System.Windows.Threading;
using Microsoft.Win32;
using Slimmark.Core;

namespace Slimmark;

/// <summary>One entry of a drop-down box. The lists are made once and only their labels change with the
/// language, because a drop-down box that gets a new list forgets which entry was chosen.</summary>
public sealed class Choice(string id, string? key, string label = "") : Observable
{
    string label = label;
    public string Id { get; } = id;
    /// <summary>The text's key, or null for a label that is the same in every language.</summary>
    public string? Key { get; } = key;
    public string Label { get => label; set => Set(ref label, value); }
}

public sealed class MainViewModel : Observable
{
    public SharedFiles Files { get; }
    public AppSettings Prefs { get; }
    public Loc L { get; }
    public EngineAbout About { get; }
    public string WorkDir { get; }
    public ObservableCollection<ImageItem> Items { get; } = [];

    EngineSettings settings;
    ImageItem? selected;
    string banner = "";
    bool bannerIsError;
    List<string> bannerFiles = [];
    bool showSettings = true;
    int generation;
    int running;
    readonly DispatcherTimer debounce;
    readonly DispatcherTimer bannerTimer;

    public MainViewModel(SharedFiles files, AppSettings prefs)
    {
        Files = files;
        Prefs = prefs;
        L = new Loc(files.Strings, LanguageFor(prefs.Language));
        About = Engine.About();
        settings = prefs.Engine ?? files.DefaultSettings;
        WorkDir = Path.Combine(Path.GetTempPath(), $"Slimmark-{Environment.ProcessId}");
        Directory.CreateDirectory(WorkDir);
        debounce = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(350) };
        debounce.Tick += (_, _) => { debounce.Stop(); Recompress(); };
        bannerTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(8) };
        bannerTimer.Tick += (_, _) => { bannerTimer.Stop(); Banner = ""; };
        Items.CollectionChanged += (_, _) => RaiseTotals();

        AddCommand = new Command(ChooseFiles);
        ClearCommand = new Command(Clear, _ => Items.Count > 0);
        PasteCommand = new Command(Paste);
        SaveAllCommand = new Command(() => SaveAll(), _ => Items.Any(i => i.IsFinished));
        SaveZipCommand = new Command(SaveZip, _ => Items.Any(i => i.IsFinished));
        ReplaceCommand = new Command(ConfirmReplace, _ => Items.Any(i => i.IsFinished));
        ToggleSettingsCommand = new Command(() => ShowSettings = !ShowSettings);
        RemoveCommand = new Command(p => { if (p is ImageItem i) Remove([i]); else if (Selected != null) Remove([Selected]); });
        SaveOneCommand = new Command(p => { if (p is ImageItem i) SaveOne(i); }, p => p is ImageItem { IsFinished: true });
        CopyCommand = new Command(p => { if (p is ImageItem i) Copy(i); }, p => p is ImageItem { IsFinished: true });
        RevealCommand = new Command(p => { if (p is ImageItem i) Shell.Reveal(i.Path); });
        PresetCommand = new Command(p => { if (p is string id && Files.Find(id) is { } preset) Settings = preset.Apply(Settings); });
        ResetCommand = new Command(() => Settings = Files.DefaultSettings);
        ChooseFolderCommand = new Command(ChooseSaveFolder);
        DismissCommand = new Command(() => Banner = "");
        ShowSavedCommand = new Command(() => Shell.RevealAll(bannerFiles));
    }

    public Command AddCommand { get; }
    public Command ClearCommand { get; }
    public Command PasteCommand { get; }
    public Command SaveAllCommand { get; }
    public Command SaveZipCommand { get; }
    public Command ReplaceCommand { get; }
    public Command ToggleSettingsCommand { get; }
    public Command RemoveCommand { get; }
    public Command SaveOneCommand { get; }
    public Command CopyCommand { get; }
    public Command RevealCommand { get; }
    public Command PresetCommand { get; }
    public Command ResetCommand { get; }
    public Command ChooseFolderCommand { get; }
    public Command DismissCommand { get; }
    public Command ShowSavedCommand { get; }

    static string LanguageFor(string choice) =>
        SharedFiles.Languages.Contains(choice) ? choice
        : CultureInfo.CurrentUICulture.TwoLetterISOLanguageName == "ta" ? "ta" : "en";

    public string T(string key, params (string, string)[] values) => L.T(key, values);

    // MARK: State for the window

    public bool IsEmpty => Items.Count == 0;
    public bool HasItems => Items.Count > 0;
    public ImageItem? Selected { get => selected; set => Set(ref selected, value); }
    public bool ShowSettings { get => showSettings; set => Set(ref showSettings, value); }
    public string Banner { get => banner; set { if (Set(ref banner, value)) Raise(nameof(HasBanner)); } }
    public bool HasBanner => banner.Length > 0;
    public bool BannerIsError { get => bannerIsError; set => Set(ref bannerIsError, value); }
    public bool BannerHasFiles => bannerFiles.Count > 0;
    public string RevealLabel => T("queue.reveal", ("fileManager", "File Explorer"));
    public string ShowSavedLabel => T("save.show", ("fileManager", "File Explorer"));

    public int BusyCount => Items.Count(i => i.IsBusy);
    public bool IsBusy => BusyCount > 0;
    public double Progress => Items.Count == 0 ? 0 : (double)(Items.Count - BusyCount) / Items.Count;
    public string CountText => Items.Count == 1 ? T("queue.countOne") : T("queue.count", ("count", Items.Count.ToString()));
    public string WorkingText => T("bottom.working", ("done", (Items.Count - BusyCount).ToString()), ("count", Items.Count.ToString()));
    public string TotalText
    {
        get
        {
            var done = Items.Where(i => i.IsFinished).ToList();
            return T("bottom.total", ("count", done.Count.ToString()), ("original", Formatting.Bytes(done.Sum(i => i.OriginalBytes))),
                     ("output", Formatting.Bytes(done.Sum(i => i.IsFinished ? i.OutputBytes : 0))));
        }
    }
    public string SavedText
    {
        get
        {
            var done = Items.Where(i => i.IsFinished).ToList();
            return T("bottom.saved", ("percent", Formatting.Saved(done.Sum(i => i.OriginalBytes), done.Sum(i => i.OutputBytes))));
        }
    }

    void RaiseTotals()
    {
        foreach (var n in new[] { nameof(IsEmpty), nameof(HasItems), nameof(BusyCount), nameof(IsBusy), nameof(Progress),
                                  nameof(CountText), nameof(WorkingText), nameof(TotalText), nameof(SavedText) })
            Raise(n);
        CommandManager.InvalidateRequerySuggested();
    }

    // MARK: Settings, for binding

    public EngineSettings Settings
    {
        get => settings;
        set
        {
            if (value.Same(settings)) return;
            settings = value;
            SettingsChanged();
        }
    }

    void Change(Action<EngineSettings> edit)
    {
        var s = settings.Clone();
        edit(s);
        Settings = s;
    }

    void SettingsChanged()
    {
        Prefs.Engine = settings;
        Prefs.Save();
        generation++;
        debounce.Stop();
        debounce.Start();
        RaiseSettings();
    }

    void RaiseSettings()
    {
        foreach (var n in new[] { nameof(Settings), nameof(PresetId), nameof(PresetTitle), nameof(IsLossy), nameof(IsLossless), nameof(Mode), nameof(Quality), nameof(QualityText),
                                  nameof(Format), nameof(ShowBackground), nameof(TargetMode), nameof(HasTarget), nameof(TargetKb), nameof(TargetReduction),
                                  nameof(TargetReductionText), nameof(ResizeMode), nameof(ResizeWidth), nameof(ResizeHeight),
                                  nameof(ResizePercent), nameof(ResizePercentText), nameof(Metadata), nameof(ColorProfile),
                                  nameof(KeepOriginal), nameof(Background), nameof(Progressive), nameof(Chroma), nameof(PngColors),
                                  nameof(Dithering), nameof(PngLevel), nameof(WebpEffort), nameof(AvifSpeed) })
            Raise(n);
    }

    /// <summary>The preset the settings match, or null for Custom. Picking one applies it.</summary>
    public string? PresetId
    {
        get => Files.PresetMatching(settings);
        set { if (value != null && Files.Find(value) is { } preset) Settings = preset.Apply(settings); }
    }
    public string PresetTitle => T("settings.preset") + (PresetId == null ? " · " + T("preset.custom") : "");
    public List<Choice> PresetChoices => List(Files.Presets.Select(p => (p.Id, (string?)("preset." + p.Id), (string?)null)).ToArray());

    public bool IsLossy { get => !settings.IsLossless; set => Change(s => s.Mode = value ? "lossy" : "lossless"); }
    public bool IsLossless { get => settings.IsLossless; set { if (value) IsLossy = false; } }
    public string Mode { get => settings.Mode; set { if (value != null) Change(s => s.Mode = value); } }
    public double Quality { get => settings.Quality; set => Change(s => s.Quality = (int)Math.Round(value)); }
    public string QualityText => settings.Quality.ToString();
    public string Format { get => settings.Format; set { if (value != null) Change(s => s.Format = value); } }
    public bool ShowBackground => settings.Format is "jpeg" or "same";
    public string Background { get => settings.Background; set { if (!string.IsNullOrWhiteSpace(value)) Change(s => s.Background = value.Trim()); } }

    public string TargetMode
    {
        get => settings.TargetKb != null ? "size" : settings.TargetReduction != null ? "reduction" : "off";
        set
        {
            if (value == null) return;
            Change(s =>
            {
                s.TargetKb = value == "size" ? s.TargetKb ?? 200 : null;
                s.TargetReduction = value == "reduction" ? s.TargetReduction ?? 50 : null;
            });
        }
    }
    public bool HasTarget => TargetMode != "off";
    public int TargetKb { get => settings.TargetKb ?? 200; set => Change(s => s.TargetKb = Math.Max(1, value)); }
    public double TargetReduction { get => settings.TargetReduction ?? 50; set => Change(s => s.TargetReduction = (int)Math.Round(value)); }
    public string TargetReductionText => $"{settings.TargetReduction ?? 50}%";

    public string ResizeMode { get => settings.Resize.Mode; set { if (value != null) Change(s => s.Resize.Mode = value); } }
    public int ResizeWidth { get => settings.Resize.Width; set => Change(s => s.Resize.Width = Math.Max(1, value)); }
    public int ResizeHeight { get => settings.Resize.Height; set => Change(s => s.Resize.Height = Math.Max(1, value)); }
    public double ResizePercent { get => settings.Resize.Percent; set => Change(s => s.Resize.Percent = Math.Round(value)); }
    public string ResizePercentText => $"{(int)settings.Resize.Percent}%";

    public string Metadata { get => settings.Metadata; set { if (value != null) Change(s => s.Metadata = value); } }
    public string ColorProfile { get => settings.ColorProfile; set { if (value != null) Change(s => s.ColorProfile = value); } }
    public bool KeepOriginal { get => settings.KeepOriginalIfLarger; set => Change(s => s.KeepOriginalIfLarger = value); }
    public bool Progressive { get => settings.Jpeg.Progressive; set => Change(s => s.Jpeg.Progressive = value); }
    public string Chroma { get => settings.Jpeg.Chroma; set { if (value != null) Change(s => s.Jpeg.Chroma = value); } }
    public string PngColors { get => settings.Png.MaxColors.ToString(); set { if (int.TryParse(value, out var n)) Change(s => s.Png.MaxColors = n); } }
    public double Dithering { get => settings.Png.Dithering; set => Change(s => s.Png.Dithering = (int)Math.Round(value)); }
    public double PngLevel { get => settings.Png.Level; set => Change(s => s.Png.Level = (int)Math.Round(value)); }
    public double WebpEffort { get => settings.Webp.Effort; set => Change(s => s.Webp.Effort = (int)Math.Round(value)); }
    public double AvifSpeed { get => settings.Avif.Speed; set => Change(s => s.Avif.Speed = (int)Math.Round(value)); }

    // Saving and language live in Prefs.
    public string Location { get => Prefs.Location; set { if (value == null) return; Prefs.Location = value; Prefs.Save(); Raise(); Raise(nameof(FolderText)); } }
    public string FolderText => Prefs.Folder is { } f ? Path.GetFileName(f.TrimEnd('\\')) : T("location.none");
    public string Suffix { get => Prefs.Suffix; set { Prefs.Suffix = value ?? ""; Prefs.Save(); Raise(); } }
    public string Existing { get => Prefs.Existing; set { if (value == null) return; Prefs.Existing = value; Prefs.Save(); Raise(); } }
    public bool KeepFolders { get => Prefs.KeepFolders; set { Prefs.KeepFolders = value; Prefs.Save(); Raise(); } }
    public bool RevealAfterSave { get => Prefs.Reveal; set { Prefs.Reveal = value; Prefs.Save(); Raise(); } }
    public string CompareMode { get => Prefs.Compare; set { if (value == null) return; Prefs.Compare = value; Prefs.Save(); Raise(); } }
    public string Language
    {
        get => Prefs.Language;
        set
        {
            if (value == null || value == Prefs.Language) return;
            Prefs.Language = value;
            Prefs.Save();
            L.SetLanguage(LanguageFor(value));
            Raise();
            RaiseChoices();
            RaiseSettings();
            foreach (var n in new[] { nameof(Location), nameof(Existing), nameof(CompareMode) }) Raise(n);
            RaiseTotals();
            foreach (var i in Items) i.RaiseAll();
        }
    }

    // The lists for the drop-down boxes, in the current language.
    readonly Dictionary<string, List<Choice>> lists = [];

    List<Choice> List((string Id, string? Key, string? Fixed)[] items, [System.Runtime.CompilerServices.CallerMemberName] string name = "")
    {
        if (!lists.TryGetValue(name, out var list))
        {
            list = items.Select(i => new Choice(i.Id, i.Key, i.Key == null ? i.Fixed ?? i.Id : T(i.Key))).ToList();
            lists[name] = list;
        }
        return list;
    }

    List<Choice> C((string Id, string Key)[] items, [System.Runtime.CompilerServices.CallerMemberName] string name = "") =>
        List(items.Select(i => (i.Id, (string?)i.Key, (string?)null)).ToArray(), name);
    public List<Choice> FormatChoices => C([("same", "format.same"), ("jpeg", "format.jpeg"), ("png", "format.png"),
                                           ("webp", "format.webp"), ("avif", "format.avif"), ("auto", "format.auto")]);
    public List<Choice> TargetChoices => C([("off", "target.off"), ("size", "target.size"), ("reduction", "target.reduction")]);
    public List<Choice> ResizeChoices => C([("off", "resize.off"), ("fit", "resize.fit"), ("percent", "resize.percent")]);
    public List<Choice> MetadataChoices => C([("remove", "metadata.remove"), ("copyright", "metadata.copyright"), ("keep", "metadata.keep")]);
    public List<Choice> ColorChoices => C([("srgb", "color.srgb"), ("keep", "color.keep")]);
    public List<Choice> ChromaChoices => C([("420", "chroma.420"), ("422", "chroma.422"), ("444", "chroma.444")]);
    public List<Choice> PngColorChoices => List([("0", "png.colorsAuto", null), ("256", null, "256"), ("128", null, "128"), ("64", null, "64"), ("32", null, "32"), ("16", null, "16")]);
    public List<Choice> LocationChoices => C([("same", "location.same"), ("folder", "location.folder"), ("ask", "location.ask")]);
    public List<Choice> ExistingChoices => C([("number", "existing.number"), ("replace", "existing.replace"), ("skip", "existing.skip")]);
    public List<Choice> LanguageChoices => List([("system", "language.system", null), ("en", null, "English"), ("ta", null, "தமிழ்")]);
    public List<Choice> CompareChoices => C([("split", "compare.split"), ("side", "compare.sideBySide"), ("flip", "compare.flip")]);

    void RaiseChoices()
    {
        foreach (var c in lists.Values.SelectMany(l => l))
            if (c.Key != null) c.Label = T(c.Key);
        foreach (var n in new[] { nameof(FolderText), nameof(ShowSavedLabel), nameof(RevealLabel), nameof(PresetTitle), nameof(EngineText) })
            Raise(n);
    }

    public string EngineText => T("about.engine", ("version", About.Version));

    // MARK: The list

    public void Add(IEnumerable<string> paths)
    {
        var exts = Files.Extensions.ToHashSet();
        var known = Items.Select(i => Path.GetFullPath(i.Path)).ToHashSet(StringComparer.OrdinalIgnoreCase);
        var added = new List<ImageItem>();

        void Consider(string file, string folder)
        {
            if (Items.Count + added.Count >= Files.Limits.MaxBatch) return;
            var full = Path.GetFullPath(file);
            if (!exts.Contains(Path.GetExtension(file).TrimStart('.').ToLowerInvariant()) || !known.Add(full)) return;
            long size;
            try { size = new FileInfo(full).Length; } catch (Exception) { return; }
            var item = new ImageItem(full, folder, size, L);
            if (size > Files.Limits.MaxFileMegabytes * 1_000_000L)
            {
                item.Permanent = true;
                item.ErrorText = T("error.fileTooLarge", ("limit", Formatting.Bytes(Files.Limits.MaxFileMegabytes * 1_000_000L)));
                item.Status = ItemStatus.Error;
            }
            added.Add(item);
        }

        foreach (var path in paths)
        {
            if (Directory.Exists(path))
            {
                var root = Path.GetFullPath(path).TrimEnd('\\', '/');
                var parent = Path.GetDirectoryName(root) ?? root;
                IEnumerable<string> files;
                try { files = Directory.EnumerateFiles(root, "*", new EnumerationOptions { RecurseSubdirectories = true, IgnoreInaccessible = true }).ToList(); }
                catch (Exception) { continue; }
                foreach (var f in files)
                {
                    var folder = Path.GetRelativePath(parent, Path.GetDirectoryName(f)!);
                    Consider(f, folder == "." ? "" : folder);
                }
            }
            else if (File.Exists(path))
            {
                Consider(path, "");
            }
        }
        if (added.Count == 0) return;
        foreach (var item in added.OrderBy(i => i.Path, StringComparer.CurrentCultureIgnoreCase))
        {
            Items.Add(item);
            LoadThumbnail(item);
        }
        Selected ??= added[0];
        Pump();
    }

    static void LoadThumbnail(ImageItem item)
    {
        var path = item.Path;
        Task.Run(() => Pictures.Load(path, 84)).ContinueWith(t => item.Thumbnail = t.Result, TaskScheduler.FromCurrentSynchronizationContext());
    }

    public void ChooseFiles()
    {
        var dialog = new OpenFileDialog
        {
            Multiselect = true,
            Filter = $"{T("drop.formats")}|" + string.Join(";", Files.Extensions.Select(e => "*." + e)),
        };
        if (dialog.ShowDialog() == true) Add(dialog.FileNames);
    }

    /// <summary>Files, or a picture, from the clipboard. A picture keeps its own bytes when the clipboard
    /// has them; only a bare bitmap is saved as a PNG first.</summary>
    public void Paste()
    {
        if (Clipboard.GetDataObject() is { } data && AddFrom(data)) return;
        if (Clipboard.ContainsImage() && Clipboard.GetImage() is { } image)
        {
            var path = Incoming.Destination(PastedDir(), "png");
            var encoder = new PngBitmapEncoder();
            encoder.Frames.Add(BitmapFrame.Create(image));
            using (var f = File.Create(path)) encoder.Save(f);
            Add([path]);
        }
    }

    /// <summary>Files, or a picture's own bytes, from a paste or a drop. False when there was neither.</summary>
    public bool AddFrom(IDataObject data)
    {
        if (Incoming.Files(data) is { Length: > 0 } paths)
        {
            Add(paths);
            return true;
        }
        if (Incoming.Picture(data) is not { } picture) return false;
        var path = Incoming.Destination(PastedDir(), picture.Ext);
        File.WriteAllBytes(path, picture.Data);
        Add([path]);
        return true;
    }

    string PastedDir()
    {
        var dir = Path.Combine(WorkDir, "pasted");
        Directory.CreateDirectory(dir);
        return dir;
    }

    public void Remove(IEnumerable<ImageItem> items)
    {
        foreach (var item in items.ToList())
        {
            Compressor.TryDelete(item.Output);
            Compressor.TryDelete(item.StandIn);
            Items.Remove(item);
            if (Selected == item) Selected = Items.FirstOrDefault();
        }
        RaiseTotals();
    }

    public void Clear() => Remove(Items);

    public void CleanUp()
    {
        try { Directory.Delete(WorkDir, true); } catch (Exception) { }
    }

    // MARK: Compressing

    void Recompress()
    {
        foreach (var item in Items.Where(i => !i.Permanent && i.Status != ItemStatus.Working)) item.Status = ItemStatus.Waiting;
        Pump();
    }

    public void Pump()
    {
        var limit = Math.Max(1, Environment.ProcessorCount - 1);
        while (running < limit && Items.FirstOrDefault(i => i.Status == ItemStatus.Waiting) is { } next)
        {
            running++;
            next.Status = ItemStatus.Working;
            var (path, standIn, s, gen, dir) = (next.Path, next.StandIn, settings, generation, WorkDir);
            var name = $"{next.Id:N}-{gen}";
            Task.Run(() => Compressor.Run(path, standIn, s, dir, name))
                .ContinueWith(t => Finish(next, gen, t.Result), TaskScheduler.FromCurrentSynchronizationContext());
        }
        RaiseTotals();
    }

    void Finish(ImageItem item, int gen, Compressor.Outcome outcome)
    {
        running--;
        if (!Items.Contains(item))
        {
            Compressor.TryDelete(outcome.Output);
        }
        else
        {
            if (outcome.StandIn != null) item.StandIn = outcome.StandIn;
            if (gen != generation)
            {
                Compressor.TryDelete(outcome.Output);
                item.Status = ItemStatus.Waiting;
            }
            else
            {
                if (item.Output != null && item.Output != outcome.Output) Compressor.TryDelete(item.Output);
                item.Result = outcome.Result;
                item.Output = outcome.Output;
                if (outcome.Result.Ok)
                {
                    item.ErrorText = null;
                    item.Status = outcome.Result.KeptOriginal ? ItemStatus.Kept : ItemStatus.Done;
                }
                else
                {
                    item.ErrorText = ErrorText(outcome.Result, item.Path);
                    item.Permanent = outcome.Result.Error is "notFound" or "unsupported" or "needsSystemDecoder" or "tooLarge" or "decodeFailed" or "readFailed";
                    item.Status = ItemStatus.Error;
                }
                if (item == Selected) Raise(nameof(Selected));
            }
        }
        Pump();
    }

    public string ErrorText(CompressResult r, string path)
    {
        var code = r.Error ?? "internal";
        if (code == "needsSystemDecoder")
        {
            var ext = Path.GetExtension(path).TrimStart('.').ToLowerInvariant();
            return ext is "heic" or "heif" ? T("error.heicWindows") : ext == "avif" ? T("error.avifWindows")
                 : T("error.needsSystemDecoder", ("format", (r.Detail ?? ext).ToUpperInvariant()));
        }
        if (code == "tooLarge") return T("error.tooLarge", ("detail", r.Detail ?? ""));
        var key = "error." + code;
        var text = T(key);
        return text == key ? T("error.internal") : text;
    }

    public List<string> Warnings(CompressResult? r) => (r?.Warnings ?? []).Select(w => T("warning." + w)).ToList();

    // MARK: Saving

    static string? AskFolder(string title)
    {
        var dialog = new OpenFolderDialog { Title = title };
        return dialog.ShowDialog() == true ? dialog.FolderName : null;
    }

    void ChooseSaveFolder()
    {
        if (AskFolder(T("output.location")) is { } f)
        {
            Prefs.Folder = f;
            Location = "folder";
            Raise(nameof(FolderText));
        }
    }

    Dictionary<string, string> Sizes(long o, long n) => new()
    {
        ["original"] = Formatting.Bytes(o),
        ["output"] = Formatting.Bytes(n),
        ["percent"] = Formatting.Saved(o, n),
    };

    string Fill(string key, Dictionary<string, string> values) => T(key, values.Select(kv => (kv.Key, kv.Value)).ToArray());

    void Show(string text, IEnumerable<string>? files = null, bool error = false)
    {
        bannerFiles = files?.ToList() ?? [];
        BannerIsError = error;
        Banner = text;
        Raise(nameof(BannerHasFiles));
        bannerTimer.Stop();
        bannerTimer.Interval = TimeSpan.FromSeconds(error ? 12 : 8);
        bannerTimer.Start();
    }

    public void SaveAll()
    {
        var ready = Items.Where(i => i.IsFinished && i.Output != null).ToList();
        if (ready.Count == 0) { Show(T("save.nothing")); return; }
        string? root = null;
        if (Prefs.Location == "folder")
        {
            root = Prefs.Folder ?? AskFolder(T("bottom.saveAll"));
            if (root == null) return;
            Prefs.Folder = root;
            Prefs.Save();
        }
        else if (Prefs.Location == "ask")
        {
            root = AskFolder(T("bottom.saveAll"));
            if (root == null) return;
        }

        var saved = new List<string>();
        var skipped = 0;
        long o = 0, n = 0;
        var pictures = Environment.GetFolderPath(Environment.SpecialFolder.MyPictures);
        foreach (var item in ready)
        {
            var dest = root ?? Path.GetDirectoryName(item.Path)!;
            if (root != null && Prefs.KeepFolders && item.Folder.Length > 0) dest = Path.Combine(dest, item.Folder);
            // Pasted pictures live in the work folder; without a chosen folder they go to Pictures.
            if (root == null && item.Path.StartsWith(WorkDir, StringComparison.OrdinalIgnoreCase)) dest = pictures;
            try
            {
                Directory.CreateDirectory(dest);
                var existing = Directory.EnumerateFiles(dest).Select(Path.GetFileName).OfType<string>();
                var name = Naming.OutputName(item.Name, Prefs.Suffix, item.Result?.Extension ?? Path.GetExtension(item.Output!).TrimStart('.'),
                                             existing, Naming.ParsePolicy(Prefs.Existing));
                if (name == null) { skipped++; continue; }
                var target = Path.Combine(dest, name);
                File.Copy(item.Output!, target, true);
                saved.Add(target);
                o += item.OriginalBytes;
                n += item.OutputBytes;
            }
            catch (Exception e)
            {
                Show(T("save.failed", ("name", item.Name), ("reason", e.Message)), error: true);
                return;
            }
        }
        var text = saved.Count == 1 ? Fill("save.doneOne", Sizes(o, n))
                 : Fill("save.done", new Dictionary<string, string>(Sizes(o, n)) { ["count"] = saved.Count.ToString() });
        if (skipped > 0) text = (saved.Count > 0 ? text + " " : "") + T("save.skipped", ("count", skipped.ToString()));
        Show(text, saved);
        if (Prefs.Reveal) Shell.RevealAll(saved);
    }

    void SaveOne(ImageItem item)
    {
        if (item.Output == null || item.Result == null) return;
        var ext = item.Result.Extension ?? "img";
        var dialog = new SaveFileDialog
        {
            FileName = Naming.OutputName(item.Name, Prefs.Suffix, ext, [], ExistingPolicy.Number) ?? item.Name,
            InitialDirectory = Path.GetDirectoryName(item.Path),
            Filter = $"{ext.ToUpperInvariant()}|*.{ext}",
        };
        if (dialog.ShowDialog() != true) return;
        try
        {
            File.Copy(item.Output, dialog.FileName, true);
            Show(Fill("save.doneOne", Sizes(item.OriginalBytes, item.OutputBytes)), [dialog.FileName]);
        }
        catch (Exception e)
        {
            Show(T("save.failed", ("name", item.Name), ("reason", e.Message)), error: true);
        }
    }

    void SaveZip()
    {
        var ready = Items.Where(i => i.IsFinished && i.Output != null).ToList();
        if (ready.Count == 0) { Show(T("save.nothing")); return; }
        var dialog = new SaveFileDialog { FileName = "Slimmark.zip", Filter = "Zip|*.zip" };
        if (dialog.ShowDialog() != true) return;
        var entries = ready.Select(i =>
        {
            var name = Naming.OutputName(i.Name, Prefs.Suffix, i.Result?.Extension ?? "img", [], ExistingPolicy.Number) ?? i.Name;
            var inZip = Prefs.KeepFolders && i.Folder.Length > 0 ? i.Folder.Replace('\\', '/') + "/" + name : name;
            return new ZipEntry(i.Output!, inZip);
        });
        if (Engine.Zip(dialog.FileName, entries) is { } code)
        {
            Show(T("save.failed", ("name", Path.GetFileName(dialog.FileName)), ("reason", T("error." + code))), error: true);
            return;
        }
        Show(T("save.zipDone", ("name", Path.GetFileName(dialog.FileName))), [dialog.FileName]);
        if (Prefs.Reveal) Shell.Reveal(dialog.FileName);
    }

    void ConfirmReplace()
    {
        var count = Items.Count(i => i.IsFinished);
        var answer = MessageBox.Show(T("replace.body", ("count", count.ToString()), ("trash", "Recycle Bin")), T("replace.title"),
                                     MessageBoxButton.OKCancel, MessageBoxImage.Question);
        if (answer == MessageBoxResult.OK) ReplaceOriginals();
    }

    /// <summary>Moves each original to the Recycle Bin and puts the compressed file in its place.</summary>
    public void ReplaceOriginals()
    {
        var saved = new List<string>();
        long o = 0, n = 0;
        foreach (var item in Items.Where(i => i.IsFinished && i.Output != null && !i.Path.StartsWith(WorkDir, StringComparison.OrdinalIgnoreCase)).ToList())
        {
            var folder = Path.GetDirectoryName(item.Path)!;
            try
            {
                Shell.Recycle(item.Path);
                var existing = Directory.EnumerateFiles(folder).Select(Path.GetFileName).OfType<string>();
                var name = Naming.OutputName(item.Name, "", item.Result?.Extension ?? "img", existing, ExistingPolicy.Number) ?? item.Name;
                var target = Path.Combine(folder, name);
                File.Copy(item.Output!, target);
                saved.Add(target);
                o += item.OriginalBytes;
                n += item.OutputBytes;
            }
            catch (Exception e)
            {
                Show(T("save.failed", ("name", item.Name), ("reason", e.Message)), error: true);
                return;
            }
        }
        Show(saved.Count == 1 ? Fill("save.doneOne", Sizes(o, n))
             : Fill("save.done", new Dictionary<string, string>(Sizes(o, n)) { ["count"] = saved.Count.ToString() }), saved);
    }

    void Copy(ImageItem item)
    {
        if (item.Output == null) return;
        var data = new DataObject();
        data.SetFileDropList(new StringCollection { item.Output });
        if (Pictures.Load(item.Output) is { } image) data.SetImage(image);
        Clipboard.SetDataObject(data, true);
    }
}
