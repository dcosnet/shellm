# Changelog — shellm

## [1.1.1] — 2026-12-26

### Fixed
- Importing a secpanel profile kept no port forwards: the parser read
  only `set …` lines, and secpanel writes forwards as `array set lfs {…}`
  / `array set rfs {…}`. Those lines are parsed (`legacy_parse_basic`
  covers it).

### Changed
- quickstart: the system-wide install puts the binary in `/usr/bin`.
- README credits link the original secpanel at themediahost.de only.
- blog: "The full shellm workflow".

## [1.1.0]

First release under this layout; see README → *What's New in 1.1.0*.
