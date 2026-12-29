<p align="center">
  <img src="assets/AppIcon.png" alt="Slimmark icon" width="128">
</p>

<h1 align="center">Slimmark</h1>

<p align="center">
  <b>Make images smaller, right on your computer.</b><br>
  A free, open-source image compressor for Mac and Windows, in English and Tamil.
</p>

<p align="center">
  Website: <a href="https://satheez.dev/apps/slimmark/">https://satheez.dev/apps/slimmark/</a>
</p>

<p align="center">
  <a href="https://github.com/satheez/slimmark/actions/workflows/ci.yml"><img src="https://github.com/satheez/slimmark/actions/workflows/ci.yml/badge.svg" alt="Build"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-5B21B6.svg" alt="Licence: MIT"></a>
  <img src="https://img.shields.io/badge/macOS-14%2B-DB2777.svg" alt="macOS 14 or later">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-EA580C.svg" alt="Windows 10 or 11">
</p>

<p align="center">
  <img src="docs/images/mac-split.png" alt="Slimmark on a Mac, comparing a sunrise photo before and after compression" width="900">
</p>

## What is Slimmark?

Photos from phones and cameras are often 5 to 10 MB each. That's too big to email, slow on a website, and it fills up your disk. Slimmark makes them much smaller, often 80 to 95% smaller, while they still look the same.

You drop your pictures on the window, Slimmark shrinks them, you check the result next to the original, and you save. That's all.

- **Free and open source.** No account, no subscription, no adverts.
- **Private.** Everything happens on your computer. Nothing is uploaded, and it works without the internet.
- **Safe.** Your original files are never changed unless you ask, and a result is never bigger than the original.
- **Mac and Windows**, in **English and தமிழ்**.

**Contents:** [Download](#download-and-install) · [How to use it](#how-to-use-it) · [Which settings to pick](#which-settings-should-i-pick) · [Screenshots](#screenshots) · [What to expect](#what-to-expect) · [Questions](#questions) · [All features](#all-features) · [For developers](#for-developers) · [Licence](#licence)

## Download and install

Go to the **[latest release](https://github.com/satheez/slimmark/releases/latest)** and download the file for your computer from **Assets** at the bottom of the page.

### Mac

You need macOS 14 Sonoma or later. It works on both Apple silicon (M1 and later) and Intel Macs.

1. Download **Slimmark-…-mac.zip** and double-click it to unzip it.
2. Drag **Slimmark** into your **Applications** folder.
3. Open Slimmark. The first time, your Mac says it can't check the app, because Slimmark isn't registered with Apple's paid developer program. Click **Done** (or **Cancel**).
4. Open **System Settings > Privacy & Security**, scroll down, and click **Open Anyway** next to Slimmark. Enter your password if asked.

From then on, Slimmark opens like any other app. On macOS 14 you can instead right-click Slimmark in Applications and choose **Open**, then **Open** again.

### Windows

You need Windows 10 or 11, 64-bit. Nothing else needs to be installed.

1. Download **Slimmark-…-windows-x64.zip**.
2. Right-click it, choose **Extract All**, and pick a folder, such as your Documents or Program Files.
3. Open **Slimmark.exe** in that folder. To find it again easily, right-click it and choose **Pin to Start**.
4. If Windows shows "Windows protected your PC", click **More info**, then **Run anyway**. This appears because the app is new and not yet signed.

For **iPhone photos (HEIC)** on Windows, install the free **HEIF Image Extensions** and **HEVC Video Extensions** from the Microsoft Store. To see **AVIF** pictures in the comparison, install **AV1 Video Extension**. Saving AVIF works without it.

## How to use it

<p align="center">
  <img src="docs/images/mac-empty.png" alt="The empty Slimmark window, ready for images" width="700">
</p>

1. **Add your pictures.** Drag photos, or a whole folder of them, onto the window. You can also click **Choose images**, or paste a picture you copied.
2. **Wait a moment.** Slimmark starts straight away. Each picture in the list shows its old size, its new size, and how much smaller it got.
3. **Check one if you like.** Click a picture in the list. Drag the line across it to compare the original (left) with the smaller one (right). Or choose **Flip** at the top and hold the **Space** bar to see the original, then let go to see the smaller one.
4. **Save.** Click **Save all**. The smaller copies are saved next to your originals with **-min** at the end of the name, such as `holiday-min.jpg`. Your originals stay as they were.

<p align="center">
  <img src="docs/images/mac-saved.png" alt="Slimmark after saving, showing how much space was saved" width="700">
</p>

Want them somewhere else, or as one zip file to send? See [Save the way you want](#save-the-way-you-want).

## Which settings should I pick?

You don't have to change anything: **Balanced** suits most photos. If you're curious:

| Preset | Pick it when | What happens |
| --- | --- | --- |
| **Smallest** | Size matters most, such as for email or a slow website | The smallest files. You may see small changes if you look closely. |
| **Balanced** (the default) | Almost always | Much smaller files that look the same. |
| **Best quality** | Photos you'll print or edit later | A little bigger, with every detail kept. |
| **Lossless** | Not a single pixel may change, such as for screenshots of text or medical images | Smaller, but not by as much. |

And for the format (under **Save as**):

| Format | Good for |
| --- | --- |
| **Same as the original** (the default) | Everything. Nothing changes for whoever opens the file. |
| **JPEG** | Photos you'll share anywhere. Every device opens them. |
| **PNG** | Screenshots, logos and pictures with transparent areas. |
| **WebP** | Websites. Smaller than JPEG and opens in every modern browser. |
| **AVIF** | Websites, when you want the very smallest file. Slower to make. |
| **Auto** | Let Slimmark try each one and keep the smallest that still looks the same. |

Under **Target size** you can also ask for "at most 500 KB", for a form or a site with a size limit, and Slimmark finds the best quality that fits.

## Screenshots

| Mac | Windows |
| --- | --- |
| ![Split view on a Mac](docs/images/mac-split.png) | ![Split view on Windows](docs/images/windows-split.png) |
| **Split view:** drag the line to compare the original (left) with the result (right). | **The same on Windows**, with the same engine and the same results. |
| ![Side by side on a Mac](docs/images/mac-side-by-side.png) | ![Side by side on Windows](docs/images/windows-side-by-side.png) |
| **Side by side**, for photos with lots of fine detail. | |
| ![Dark mode on a Mac](docs/images/mac-dark.png) | ![Dark mode on Windows](docs/images/windows-dark.png) |
| **Dark mode** follows your system. | |
| ![A transparent logo on a Mac](docs/images/mac-png.png) | ![A transparent logo on Windows](docs/images/windows-png.png) |
| **PNGs with transparency** keep their transparent areas. | |
| ![WebP output on a Mac](docs/images/mac-webp.png) | ![WebP output on Windows](docs/images/windows-webp.png) |
| **Change the format** and every image is compressed again. | |
| ![Saved banner on a Mac](docs/images/mac-saved.png) | ![Saved banner on Windows](docs/images/windows-saved.png) |
| **Save all** tells you how much space you saved. | |
| ![Tamil on a Mac](docs/images/mac-tamil.png) | ![Tamil on Windows](docs/images/windows-tamil.png) |
| **தமிழ்:** the whole app is also in Tamil. | |
| ![Empty window on a Mac](docs/images/mac-empty.png) | ![Empty window on Windows](docs/images/windows-empty.png) |
| **Start** by dropping images or folders on the window. | |

The pictures in these screenshots are drawn by [`scripts/make-samples.py`](scripts/make-samples.py) and live in [`docs/samples`](docs/samples), so you can try them yourself. The screenshots are made by the apps themselves on GitHub's Mac and Windows machines, every time the app is built.

## What to expect

These are real results on the sample pictures in [`docs/samples`](docs/samples), with the Balanced preset and the same format as the original:

| Picture | Original | Slimmark | Smaller by | Score |
| --- | ---: | ---: | ---: | ---: |
| Sunrise over the hills (JPEG, 3600 × 2400) | 6.7 MB | 329 KB | 95% | 91 |
| Lake at dusk (JPEG, 3200 × 2133) | 6.1 MB | 396 KB | 94% | 91 |
| City at night (JPEG, 3000 × 2000) | 6.2 MB | 628 KB | 90% | 93 |
| Dashboard screenshot (PNG, 2400 × 1500) | 103 KB | 49 KB | 52% | 100 |
| Team logo (PNG with transparency, 1400 × 1400) | 54 KB | 8 KB | 85% | 100 |
| **All five** | **19.2 MB** | **1.4 MB** | **93%** | |

Your own photos will differ. Photos straight from a camera or a phone usually shrink the most, and images that were already compressed shrink less.

## Questions

**Is it really free?** Yes. Slimmark is open source under the MIT licence. There's no paid version, no account and no adverts.

**Are my pictures uploaded anywhere?** No. Slimmark never connects to the internet. Everything happens on your computer, and it works offline.

**Will my photos look worse?** With the Balanced preset, almost always not in a way you can see. Every result gets a score: around 90 or more looks the same as the original to most people, and around 70 is still good for the web. Compare any picture before you save it, and if you're unsure, choose Best quality.

**Does it change or delete my originals?** No. It saves new copies with -min at the end of the name. Only **Replace originals** touches them, and even then the originals go to the Trash or Recycle Bin, so you can get them back.

**What about photo details, such as where a photo was taken?** They're removed by default, which keeps your location private when you share a photo. You can keep the author and copyright, or keep everything, under **Photo details**.

**Why did one picture hardly get smaller?** It was probably compressed well already, such as a picture saved from a website. If a result would be bigger than the original, Slimmark keeps the original.

**Why does my Mac or Windows warn me the first time?** Apple and Microsoft show a warning for apps that aren't signed with a paid developer certificate. Slimmark is safe to open, and its code is all here to read. The steps under [Download and install](#download-and-install) get you past the warning once.

**How many pictures at once?** Up to 1,000 at a time, each up to 250 MB and 100 megapixels. Slimmark works on several at once, using all but one of your processor's cores.

## All features

### Add images any way you like

- **Drop** images or whole folders on the window, or on the app's icon.
- **Paste** an image you copied from a browser or a screenshot tool (⇧⌘V on a Mac, Ctrl+V on Windows). A picture that arrives as a JPEG, PNG or WebP keeps its own bytes, so the size you see is its real size. Only a bare screen copy is saved as a PNG first.
- **Choose** files with Add (⌘O or Ctrl+O).
- **Open with Slimmark** from Finder or File Explorer.
- Up to 1,000 images at a time. Slimmark starts compressing straight away, several at once, using all but one of your processor's cores.

### Formats

| | Reads | Saves as |
| --- | --- | --- |
| JPEG | ✓ | ✓ |
| PNG | ✓ | ✓ |
| WebP | ✓ | ✓ |
| AVIF | ✓ | ✓ |
| HEIC / HEIF (iPhone photos) | ✓ | |
| TIFF, BMP, GIF | ✓ | |

Save as the **same format** as the original, pick a format for everything, or let Slimmark choose **Auto**: it tries each format and keeps the smallest file that still looks the same.

### Compare before you save

- **Split:** drag a line across the picture, with the original on one side and the result on the other.
- **Side by side:** both pictures next to each other.
- **Flip:** hold Space to see the original, let go to see the result. The quickest way to spot a difference.
- **Fit or 100%:** look at the whole picture, or at every pixel.
- **A quality score** for every result, from [SSIMULACRA 2](https://github.com/cloudinary/ssimulacra2). Around 90 or more looks the same as the original to most people; around 70 is still good for the web.
- Warnings when something changed that you might care about, such as transparent areas being filled with a background colour in a JPEG.

### Control how small

- **Presets:** Smallest, Balanced, Best quality and Lossless.
- **Quality** from 1 to 100, or **lossless**, where no pixel changes.
- **Target size:** at most a number of KB, or at least a percentage smaller. Slimmark searches for the highest quality that fits.
- **Resize:** fit inside a width and height, set just the width or the height, or scale by a percentage. Images are never made larger.
- Change any setting and every image in the list is compressed again.

### Save the way you want

- Next to the originals, in a folder you choose, or ask each time.
- Add a suffix such as `-min`, and choose what happens when a file with that name exists: add a number, replace it, or skip it.
- Keep the sub-folders of a dropped folder.
- **Save as zip** to get everything in one file.
- **Replace originals:** the originals go to the Trash or the Recycle Bin, so you can still get them back.
- **Copy** one result to paste it into a chat or a document.
- **Never bigger:** if a result would be bigger than the original, Slimmark keeps the original.

### Keyboard shortcuts

| | Mac | Windows |
| --- | --- | --- |
| Add images | ⌘O | Ctrl+O |
| Paste an image | ⇧⌘V | Ctrl+V |
| Save all | ⌘S | Ctrl+S |
| Save as zip | ⇧⌘S | Ctrl+Shift+S |
| Show or hide settings | ⌘, | Ctrl+, |
| See the original (Flip view) | Hold Space | Hold Space |
| Remove from the list | Delete | Delete |

### Every setting

| Setting | What it does |
| --- | --- |
| Preset | Smallest, Balanced, Best quality or Lossless. Changing a setting below turns it into Custom. |
| Mode | Lossy makes much smaller files with changes you usually can't see. Lossless changes no pixel. |
| Quality | 1 to 100. Higher looks better and makes bigger files. |
| Format | Same as the original, JPEG, PNG, WebP, AVIF or Auto. |
| Background | The colour that fills transparent areas when the result is a JPEG. |
| Target size | At most this many KB, or at least this much smaller. |
| Resize | Fit inside a width and height, a width, a height, or a percentage. |
| Photo details | Remove all (the default), keep the author and copyright, or keep everything. Location is removed unless you keep everything. |
| Colour profile | Convert to sRGB (the default, best for the web), or keep the original profile. |
| JPEG | Progressive loading, and colour detail: 4:2:0 (smallest), 4:2:2 or 4:4:4 (sharpest colour edges). |
| PNG | The number of colours, dithering, and how hard to try. |
| WebP and AVIF | How much time to spend making the file smaller. |
| Saving | Where to save, the suffix, what to do with files that exist, keeping sub-folders, and showing the files when done. |
| Language | System, English or Tamil. |

### Limits

- Files up to 250 MB and 100 megapixels each.
- Photo details are kept in JPEG and AVIF results only.
- Colour profiles can be kept in JPEG and PNG results; other formats are converted to sRGB.
- Only the first frame of an animated GIF is kept.
- AVIF takes longer to make than the other formats, especially at the higher effort settings.

## For developers

Everything below is for people who want to build Slimmark, script it, or see how it works.

### Command line

The engine also comes as a small command-line tool, handy for scripts and for testing:

```sh
cargo run --release -p slimmark-cli -- compress --out compressed photos/
cargo run --release -p slimmark-cli -- compress --format webp --max 1920 photo.jpg
cargo run --release -p slimmark-cli -- bench docs/samples
```

Options: `--out <folder>`, `--format <same|jpeg|png|webp|avif|auto>`, `--quality <1-100>`, `--lossless`, `--target-kb <n>`, `--max <pixels>`, and `--settings '<json>'` for anything else. `bench` compresses without saving and prints the sizes, scores and times.

### How it works

Both apps share one engine, written in Rust, so the same settings make the same files on a Mac and on Windows.

| Format | Encoder |
| --- | --- |
| JPEG | [mozjpeg](https://github.com/mozilla/mozjpeg): progressive, with trellis quantisation |
| PNG | [exoquant](https://github.com/exoticorn/exoquant-rs) to reduce colours, then [oxipng](https://github.com/shssoichiro/oxipng). Screenshots are also tried without reducing colours, and the smaller file wins. |
| WebP | [libwebp](https://chromium.googlesource.com/webm/libwebp), lossy or lossless |
| AVIF | [rav1e](https://github.com/xiph/rav1e) through [ravif](https://github.com/kornelski/cavif-rs) |

- **Scores** come from [SSIMULACRA 2](https://github.com/cloudinary/ssimulacra2) and **colour profiles** are converted with [Little CMS](https://www.littlecms.com).
- **HEIC and AVIF** are read by the system: ImageIO on a Mac and the Windows Imaging Component on Windows.
- **Target size** uses a search over the quality, scoring each try, so it stops as soon as it finds the best quality that fits.
- The **Mac app** is SwiftUI and links the engine as a static library. The **Windows app** is WPF on .NET 10 and loads the engine as a DLL. They talk to the engine through a small C interface that passes JSON.
- Presets, limits, text in both languages and test cases live in [`shared/`](shared), and both apps test against the same cases, so they can't drift apart.
- Every build runs the engine's tests and a **self-test** in each app on GitHub's Mac and Windows machines: it makes test images, compresses them in every format, and checks the results.

### Building from source

You need [Rust](https://rustup.rs) and [NASM](https://www.nasm.us).

```sh
# Mac (macOS 14+, Xcode 16): builds the engine, runs the tests and makes mac/build/Slimmark.app
brew install nasm
./mac/build.sh --run
```

```powershell
# Windows (.NET 10 SDK): builds the engine, runs the tests and makes windows/out/x64/Slimmark.exe
choco install nasm
./windows/build.ps1
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the layout of the repository, the tests and how to make a release.

| Folder | What's in it |
| --- | --- |
| [`core/`](core) | The engine, in Rust |
| [`cli/`](cli) | The command-line tool |
| [`mac/`](mac) | The Mac app, in Swift and SwiftUI |
| [`windows/`](windows) | The Windows app, in C# and WPF |
| [`shared/`](shared) | Presets, limits, English and Tamil text, and shared test cases |
| [`scripts/`](scripts) | Checks for `shared/`, and the scripts that draw the icon and the sample pictures |

## Licence

MIT. See [LICENSE](LICENSE). The encoders and libraries Slimmark uses are listed with their licences in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
