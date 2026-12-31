# Hosted launcher

The standard launcher reads a local installation. This packaging step generates a separate static output for a host with its own game archives. It preserves the same browser profile and save database. Use one immutable release directory per deployment.

1. Rebuild all eight archives in `conversion/assets` using the converter from the same commit as the client. Regenerate the skin with `python web/skin.py conversion`.
2. Run `web/release.ps1` and `web/release.ps1 -WebGL`. Supply matching warm-up lists at `web/staged/pipelines.json` and `web/staged-gl/programs.json`. These files stay outside Git.
3. Put the optional launcher portrait at `OUT/skin/vampire.jpg`. Run `python web/hosted/package.py OUT VERSION CDN_BASE` from the repository root. Supply an HTTPS base URL without the release suffix.
4. Upload the eight ZIP files under `CDN_BASE/VERSION/assets/`. Copy `OUT/VERSION/assets/archives.json`, `hints.json` and both staged directories to the corresponding CDN paths. Serve engine.bin as raw bytes without a Content-Encoding header. The CDN must allow cross-origin GET requests and single byte ranges with status 206.
5. Serve the release directory and skin from OUT on the site. Check the JS modules, shader lists, archive lengths and engine hashes before replacing game.html and finally index.html. Keep previous directories available for active sessions. Roll back by restoring both entry pages.

On localhost the package reads archives from the same origin. Mount the ZIPs at /VERSION/assets/ using a server with byte-range support. Verify a fresh profile in each renderer and a repeat launch with the same profile.
