using System.Windows.Media.Imaging;
using Slimmark.Core;

namespace Slimmark;

public enum ItemStatus { Waiting, Working, Done, Kept, Error }

/// <summary>One image in the list.</summary>
public sealed class ImageItem(string path, string folder, long bytes, Loc loc) : Observable
{
    ItemStatus status = ItemStatus.Waiting;
    CompressResult? result;
    string? output;
    string? errorText;
    BitmapSource? thumbnail;

    public Guid Id { get; } = Guid.NewGuid();
    public string Path { get; } = path;
    /// <summary>The folder inside a dropped folder ("Holiday\Day 1"), or "" for files added on their own.</summary>
    public string Folder { get; } = folder;
    public long Bytes { get; } = bytes;
    public string Name => System.IO.Path.GetFileName(Path);
    /// <summary>Errors about the file itself, which another try with other settings won't fix.</summary>
    public bool Permanent { get; set; }
    public string? StandIn { get; set; }

    public ItemStatus Status { get => status; set { if (Set(ref status, value)) RaiseAll(); } }
    public CompressResult? Result { get => result; set { result = value; RaiseAll(); } }
    public string? Output { get => output; set { if (Set(ref output, value)) Raise(nameof(Output)); } }
    public string? ErrorText { get => errorText; set { if (Set(ref errorText, value)) RaiseAll(); } }
    public BitmapSource? Thumbnail { get => thumbnail; set => Set(ref thumbnail, value); }

    public bool IsFinished => Status is ItemStatus.Done or ItemStatus.Kept;
    public bool IsBusy => Status is ItemStatus.Waiting or ItemStatus.Working;
    public bool IsError => Status == ItemStatus.Error;
    public bool IsDone => Status == ItemStatus.Done;
    public bool IsKept => Status == ItemStatus.Kept;
    public long OriginalBytes => Result?.OriginalBytes ?? Bytes;
    public long OutputBytes => Result?.OutputBytes ?? 0;
    public bool Smaller => IsFinished && OutputBytes < OriginalBytes;

    /// <summary>The line under the name: sizes, or what is happening.</summary>
    public string Detail => Status switch
    {
        ItemStatus.Waiting => loc["status.waiting"],
        ItemStatus.Working => loc["status.working"],
        ItemStatus.Error => ErrorText ?? loc["status.error"],
        ItemStatus.Kept => loc["status.kept"],
        _ => loc.T("stats.size", ("original", Formatting.Bytes(OriginalBytes)), ("output", Formatting.Bytes(OutputBytes))),
    };

    public string Change => IsDone ? Formatting.Percent(OriginalBytes, OutputBytes) : "";

    public void RaiseAll()
    {
        foreach (var name in new[] { nameof(Status), nameof(Result), nameof(ErrorText), nameof(IsFinished), nameof(IsBusy),
                                     nameof(IsError), nameof(IsDone), nameof(IsKept), nameof(OriginalBytes), nameof(OutputBytes),
                                     nameof(Smaller), nameof(Detail), nameof(Change) })
            Raise(name);
    }
}
