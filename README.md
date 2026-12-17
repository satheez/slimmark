# Slimmark

<img src="assets/AppIcon.png" alt="" width="96" align="right">

A small, free app for Mac and Windows that makes images smaller, right on your computer. Drop in photos, screenshots or whole folders, and Slimmark compresses them with the best open-source encoders, shows you the result next to the original, and saves them where you want. Nothing is uploaded. The app is available in English and Tamil.

[![Build](https://github.com/satheez/slimmark/actions/workflows/ci.yml/badge.svg)](https://github.com/satheez/slimmark/actions/workflows/ci.yml)
[![Licence: MIT](https://img.shields.io/badge/licence-MIT-5B21B6.svg)](LICENSE)
![Mac and Windows](https://img.shields.io/badge/Mac%20%7C%20Windows-DB2777.svg)

## What it does

- **Drop and go:** drop images or folders, paste an image, or choose files. Slimmark starts compressing at once, several images at a time.
- **Formats:** reads JPEG, PNG, WebP, AVIF, HEIC, TIFF, BMP and GIF. Saves as the same format, JPEG, PNG, WebP or AVIF, or picks the smallest that looks the same.
- **Presets:** Smallest, Balanced, Best quality and Lossless. Change any setting and the images are compressed again.
- **Target size:** ask for at most a number of KB, or at least a percentage smaller, and Slimmark finds the highest quality that fits.
- **Resize:** fit inside a width and height, or by percent. Images are never made larger.
- **Compare:** drag a split between the original and the result, see them side by side, or hold Space to flip between them, at fit or 100%. A score says how close the result looks to the original.
- **Photo details:** removed by default. Keep the author and copyright, or keep everything. Location is always removed unless you keep everything.
- **Saving:** next to the originals, in a folder you choose, or ask each time. Add a suffix such as `-min`, choose what happens when a file already exists, keep the sub-folders of a dropped folder, save as a zip, or replace the originals and move them to the Trash or Recycle Bin.
- **Never bigger:** if a result would be bigger than the original, Slimmark keeps the original.

## How it compresses

| Format | Encoder | Notes |
| --- | --- | --- |
| JPEG | [mozjpeg](https://github.com/mozilla/mozjpeg) | Progressive, with trellis quantisation; 4:2:0, 4:2:2 or 4:4:4 colour |
| PNG | [exoquant](https://github.com/exoticorn/exoquant-rs) and [oxipng](https://github.com/shssoichiro/oxipng) | Fewer colours for lossy PNGs, then lossless optimisation |
| WebP | [libwebp](https://chromium.googlesource.com/webm/libwebp) | Lossy or lossless |
| AVIF | [rav1e](https://github.com/xiph/rav1e) through [ravif](https://github.com/kornelski/cavif-rs) | Smallest files, slower to make |

The score comes from [SSIMULACRA 2](https://github.com/cloudinary/ssimulacra2). The engine is written in Rust and shared by both apps, so the same settings make the same files on Mac and Windows.

## Install

Slimmark isn't released yet. To build it yourself, see [CONTRIBUTING.md](CONTRIBUTING.md).

- **Mac:** macOS 14 or later, on Apple silicon or Intel.
- **Windows:** Windows 10 or 11, 64-bit. To open HEIC photos, install **HEIF Image Extensions** and **HEVC Video Extensions** from the Microsoft Store. For AVIF, install **AV1 Video Extension**.

## Good to know

- Photo details are kept in JPEG and AVIF results only.
- Colour profiles can be kept in JPEG and PNG results; other formats are converted to sRGB.
- Only the first frame of an animated GIF is kept.
- Windows can only show AVIF results in the comparison when the AV1 Video Extension is installed. The files themselves are fine either way.

## Licence

MIT. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
