# Security

If you find a security problem in Slimmark, please don't open a public issue. Use **Report a vulnerability** on the repository's Security tab, and I'll reply there.

## What Slimmark does to stay safe

- It never uploads anything. Images are read and compressed on your computer, and the app makes no network connections.
- It writes results into its own temporary folder first, and only copies them next to your files when you save.
- Replacing originals moves them to the Trash or Recycle Bin, so they can be brought back.
- The apps refuse files over 250 MB, and the engine checks an image's size before reading it and refuses anything over 400 megapixels, so a crafted file can't use up all the memory.
- Photo details, including location, are removed by default.
