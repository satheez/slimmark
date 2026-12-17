# Third-party notices

Slimmark is MIT-licensed (see LICENSE). Its image engine, in `core/`, is built from these open-source libraries, which are compiled into the app:

| Library | What Slimmark uses it for | Licence |
| --- | --- | --- |
| [mozjpeg](https://github.com/mozilla/mozjpeg) (through the `mozjpeg` crate) | JPEG compression | IJG, BSD-3-Clause, zlib |
| [libwebp](https://chromium.googlesource.com/webm/libwebp) (through the `webp` and `libwebp-sys` crates) | WebP compression | BSD-3-Clause (library); MIT (crates) |
| [rav1e](https://github.com/xiph/rav1e) and [ravif](https://github.com/kornelski/cavif-rs) | AVIF compression | BSD-2-Clause, BSD-3-Clause |
| [oxipng](https://github.com/shssoichiro/oxipng) | Lossless PNG optimisation | MIT |
| [exoquant](https://github.com/exoticorn/exoquant-rs) | Reducing PNG colours | MIT |
| [image](https://github.com/image-rs/image) and [png](https://github.com/image-rs/image-png) | Reading images, resizing | MIT or Apache 2.0 |
| [Little CMS](https://www.littlecms.com) (through the `lcms2` crates) | Converting colour profiles to sRGB | MIT |
| [ssimulacra2](https://github.com/rust-av/ssimulacra2) | Measuring how close the result looks to the original | BSD-2-Clause |
| [zip](https://github.com/zip-rs/zip2) | Saving results as a zip | MIT |
| [serde](https://serde.rs) and serde_json | Settings and results between the apps and the engine | MIT or Apache 2.0 |

The libraries these depend on use MIT, Apache 2.0, BSD, zlib, Unicode or similar permissive licences. `cargo metadata` lists every one.

HEIC and AVIF photos are opened by the computer itself: ImageIO on a Mac, and the Windows Imaging Component with Microsoft's image extensions on Windows. Slimmark doesn't include a HEIC decoder.
