# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.9.4] - 2026-11-30

### Fixed

- Fixed predownload downloading to /tmp instead of configured temporary directory
- Fixed error formatting for insufficient free space

## [1.9.3] - 2026-11-11

### Fixed

- Fixed game repair

## [1.9.2] - 2026-11-03

### Fixed

- Fixed the launcher being unable to create the game directory

### Added

- Added config setting to adjust the amount of threads used by the downloader/updater

## [1.9.1] - 2026-11-03

### Fixed

- Fixed "Game directory is not empty" error when trying to resume a download

## [1.9.0] - 2026-10-29

### Fixed

- Fixed "Permission denied" error when updating the game

### Changed

- Downgraded sophon-tools to an earlier version to address updating issues

## [1.8.0] - 2026-10-28

### Fixed

- Fixed app icon rendering during loading

### Changed

- Migrated to sophon-tools.
- Updated dependencies

## [1.7.1] - 2026-09-11

### Fixed

- Fixed %temp% and %game% command keywords being mixed up

### Changed

- Launcher will now only prompt to install DX12 dependencies when DX12 is enabled

## [1.7.0] - 2026-08-05

### Added

- Added option to enable DirectX 12 support
- Added NTSync as a wine sync method (cosmetic/no-op, NTSync is used automatically on supported wine versions)
- Added command-line arguments help text

### Changed

- Improved readability of progress bar text

## [1.6.6] - 2026-05-27

### Fixed

- Fixed "path is not mounted" error in some edge cases related to btrfs subvolumes

## [1.6.5] - 2026-05-16

### Added

- Added additional methods of detecting game version

### Fixed

- Fixed game version detection on import

## [1.6.4] - 2026-05-09

### Fixed

- Fixed "Path not mounted" error when checking for free space during component download

## [1.6.3] - 2026-05-08

### Added

- Added "Remake prefix" button
- Added "Import game" button
- Added setting to enable Winewayland to make the game use Wayland instead of X11
- Added a setting to enable "Timeout fix"
- Added automatic detection and suggestion for the "Timeout fix" setting

### Fixed

- Fixed a panic when the launcher folder is a broken symlink, the launcher will exit with an
  error message instead
- Fixed search url extractor

### Changed

- Changed .version file format to be a textual file that can be edited in a text editor.
  Old format files will still work correctly and will be overwritten on game update.

## [1.6.2] - 2026-01-03

### Added

- The video background will now pause when the game is launched
- The video background is muted (the audio output still exists, file's audio is ignored)

### Changed

- Changed the way the video background is displayed, improving the look when the window is resized

## [1.6.1] - 2025-12-15

### Added

- Added support for animated backgrounds (can be turned off in the settings)
- Added support for selecting the background via config file if there are multiple

### Fixed

- Fixed signal search error message in english

### Removed

- Removed imagemagick dependency

## [1.6.0] - 12.11.2025

### Added

- Added support for layered launcher backgrounds (background separate from text)

### Fixed

- Fixed size of images in the "Appearance" preferences section (most noticeable on flatpak)
- Updated default window size in classic appearance option to match the other launchers

### Changed

- Removed dwebp dependency, replaced by imagemagick

## [1.5.0] - 22.09.2025

### Added

- Added DXVK installation check for broken dxvk installations

## [1.4.0] - 13.09.2025

### Added

- Added ability to extract the signal search history URL

### Changed

- Removed support for launching with Proton from the launcher.
  Launching with proton externally is unaffected.

## [1.3.0] - 09.10.2024

### Removed

- Removed Discord RPC support

## [1.2.1] - 02.09.2024

### Fixed

- Fixed gamescope config file layout

## [1.2.0] - 01.09.2024

### Added

- Apply chmod 755 to extracted files if 7z was used

### Changed

- Reworked gamescope settings

### Fixed

- Create cache folder if it doesn't exist
- (potentially) fixed a bug with pre-download button
- Fixed calculation of unpacked files size due to API changes
- Respect downloaded file size in free space check

## [1.1.0] - 16.08.2024

### Added

- Respect root `.version` file for game version parsing
- Added disabling of 2 new telemetry servers

### Fixed

- Create cache folder if it doesn't exist

### Changed

- Prioritize parsed game version over the API response

### Removed

- Removed migrate installation feature

## [1.0.1] - 05.07.2024

### Fixed

- Fixed infinite updates loop on minor game patches (notably 1.0.1)
- Fixed prefix paths for proton builds for game drives mapping

### Changed

- Removed xdelta3 runtime dependency, updated dwebp package name for fedora

## [1.0.0] - 04.07.2024

🚀 Initial release

<br>

[unreleased]: https://github.com/an-anime-team/sleepy-launcher/compare/1.9.4...next
[1.9.4]: https://github.com/an-anime-team/sleepy-launcher/compare/1.9.3...1.9.4
[1.9.3]: https://github.com/an-anime-team/sleepy-launcher/compare/1.9.2...1.9.3
[1.9.2]: https://github.com/an-anime-team/sleepy-launcher/compare/1.9.1...1.9.2
[1.9.1]: https://github.com/an-anime-team/sleepy-launcher/compare/1.9.0...1.9.1
[1.9.0]: https://github.com/an-anime-team/sleepy-launcher/compare/1.8.0...1.9.0
[1.8.0]: https://github.com/an-anime-team/sleepy-launcher/compare/1.7.1...1.8.0
[1.7.1]: https://github.com/an-anime-team/sleepy-launcher/compare/1.7.0...1.7.1
[1.7.0]: https://github.com/an-anime-team/sleepy-launcher/compare/1.6.6...1.7.0
[1.6.6]: https://github.com/an-anime-team/sleepy-launcher/compare/1.6.5...1.6.6
[1.6.5]: https://github.com/an-anime-team/sleepy-launcher/compare/1.6.4...1.6.5
[1.6.4]: https://github.com/an-anime-team/sleepy-launcher/compare/1.6.3...1.6.4
[1.6.3]: https://github.com/an-anime-team/sleepy-launcher/compare/1.6.2...1.6.3
[1.6.2]: https://github.com/an-anime-team/sleepy-launcher/compare/1.6.1...1.6.2
[1.6.1]: https://github.com/an-anime-team/sleepy-launcher/compare/1.6.0...1.6.1
[1.6.0]: https://github.com/an-anime-team/sleepy-launcher/compare/1.5.0...1.6.0
[1.5.0]: https://github.com/an-anime-team/sleepy-launcher/compare/1.4.0...1.5.0
[1.4.0]: https://github.com/an-anime-team/sleepy-launcher/compare/1.3.0...1.4.0
[1.3.0]: https://github.com/an-anime-team/sleepy-launcher/compare/1.2.1...1.3.0
[1.2.1]: https://github.com/an-anime-team/sleepy-launcher/compare/1.2.0...1.2.1
[1.2.0]: https://github.com/an-anime-team/sleepy-launcher/compare/1.1.0...1.2.0
[1.1.0]: https://github.com/an-anime-team/sleepy-launcher/compare/1.0.1...1.1.0
[1.0.1]: https://github.com/an-anime-team/sleepy-launcher/compare/1.0.0...1.0.1
[1.0.0]: https://github.com/an-anime-team/sleepy-launcher/releases/tag/1.0.0
