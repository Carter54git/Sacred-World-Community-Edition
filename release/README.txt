OpenSacred
==========

An open-source engine for Sacred Gold 2.28, which plays the game from your own copy of it.
https://github.com/zarcsis/OpenSacred

This archive holds no file of the game. You need your own installation of Sacred Gold 2.28
(English) from GOG or Steam.

Playing
-------

1. Unpack the archive into a folder of its own and run opensacred-game.exe.
2. At its first start the game finds your installation of Sacred Gold (GOG's or Steam's) and makes
   its assets from it, once: it takes some minutes and 11 GB of free disk space for its time, and
   leaves about 2.5 GB in %LOCALAPPDATA%\OpenSacred\assets. If it does not find the installation,
   it asks for its folder.
3. After an update of OpenSacred that changes the asset format, the game makes its assets again
   at its first start; pass --reconvert to force a full reconversion manually.

Windows may warn about the unsigned program at its first run: More info, then Run anyway.

The settings, the keys, the saves and the exported heroes are in %APPDATA%\OpenSacred
(settings.toml, controls.toml, saves, heroes), and the logs (opensacred.log and
opensacred-error.log on startup failures or crashes) are in %LOCALAPPDATA%\OpenSacred\logs. To
remove OpenSacred, delete this folder and %LOCALAPPDATA%\OpenSacred, and with the settings, saves
and heroes %APPDATA%\OpenSacred.

Problems and questions
----------------------

Report a problem with the Bug form at https://github.com/zarcsis/OpenSacred/issues, with the
newest log of %LOCALAPPDATA%\OpenSacred\logs attached; ask at
https://github.com/zarcsis/OpenSacred/discussions. CONTRIBUTING.md on GitHub tells more.

What is in the archive
----------------------

- opensacred-game.exe, the game, and opensacred-convert.exe, the converter it runs: MIT OR
  Apache-2.0 (LICENSE-MIT, LICENSE-APACHE); THIRD-PARTY-NOTICES.md and THIRD-PARTY-LICENSES.html
  name the code and fonts they hold of others and their licenses, and FiraMono-LICENSE.txt is the
  license of the game's Fira Mono font.
- ffmpeg.exe, which the converter runs for the sound, the cutscenes and some textures: FFmpeg
  under the LGPL 2.1 or later, with libopus and SVT-AV1; FFMPEG.md names its sources, and
  ffmpeg-licenses/ holds the licenses.

The release offers beside this archive OpenSacred-<version>-third-party-sources.tar: the sources
of FFmpeg, libopus and SVT-AV1, and of the crates under a copyleft license (the MPL-2.0) that the
game and the converter are built with.

Sacred and Sacred Gold are trademarks of their owner. OpenSacred is not affiliated with, endorsed
by or sponsored by THQ Nordic, Ascaron Entertainment, GOG or Valve.
