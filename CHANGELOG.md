# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [2.0.0](https://github.com/Rolv-Apneseth/clipvault/compare/v1.3.0...v2.0.0) - 2026-12-19

### Performance

- disable PRAGMA settings other than WAL journal mode
- *(store)* check window ignore pattern before any other processing
- *(store)* only initialise database collection after setting up clipboard entry
- *(store)* don't inspect buffer content twice when checking ignore patterns
- *(list)* optimise single-threaded case and avoid storing all preview output

## [1.3.0](https://github.com/Rolv-Apneseth/clipvault/compare/v1.2.0...v1.3.0) - 2026-07-11

### Added

- allow specifying fields to list for each entry
- ignore entries based on the currently focused window

## [1.2.0](https://github.com/Rolv-Apneseth/clipvault/compare/v1.1.1...v1.2.0) - 2026-05-02

### Performance

- improve list performance with multi-threading

### Added

- show byte count for any binary data

### Fixed

- spacing for binary data preview

## [1.1.1](https://github.com/Rolv-Apneseth/clipvault/compare/v1.1.0...v1.1.1) - 2025-12-14

### Performance

- apply some SQlite options for performance
- use `BufWriter` to write to stdout
- only run `VACUUM` when estimated free space is over 1MB

### Fixed

- shrink DB after deleting all entries

## [1.1.0](https://github.com/Rolv-Apneseth/clipvault/compare/v1.0.6...v1.1.0) - 2025-11-05

### Refactor

- bump max number of log files to be stored to 7 (n+1) ([#29](https://github.com/Rolv-Apneseth/clipvault/pull/29))

### Added

- ignore pattern for `store` ([#25](https://github.com/Rolv-Apneseth/clipvault/pull/25))

### Fixed

- limit number of log files ([#28](https://github.com/Rolv-Apneseth/clipvault/pull/28))

## [1.0.6](https://github.com/Rolv-Apneseth/clipvault/compare/v1.0.5...v1.0.6) - 2025-10-29

### Fixed

- limit database size ([#23](https://github.com/Rolv-Apneseth/clipvault/pull/23))

## [1.0.5](https://github.com/Rolv-Apneseth/clipvault/compare/v1.0.4...v1.0.5) - 2025-10-08

### Fixed

- include newline at the end of `list` output ([#21](https://github.com/Rolv-Apneseth/clipvault/pull/21))

## [1.0.4](https://github.com/Rolv-Apneseth/clipvault/compare/v1.0.3...v1.0.4) - 2025-10-07

### Testing

- additional test cases for text truncation based on grapheme clusters

### Security

- ensure that on creation, the DB file only gives read-write permissions to the owner ([#20](https://github.com/Rolv-Apneseth/clipvault/pull/20))

## [1.0.3](https://github.com/Rolv-Apneseth/clipvault/compare/v1.0.2...v1.0.3) - 2025-09-03

### Fixed

- truncate text for previews on grapheme clusters, not unicode code points ([#12](https://github.com/Rolv-Apneseth/clipvault/pull/12))

## [1.0.2](https://github.com/Rolv-Apneseth/clipvault/compare/v1.0.1...v1.0.2) - 2025-09-02

### Fixed

- only get required content for previews ([#11](https://github.com/Rolv-Apneseth/clipvault/pull/11))

## [1.0.1](https://github.com/Rolv-Apneseth/clipvault/compare/v1.0.0...v1.0.1) - 2025-08-30

### Other

- *(deps)* bump tracing-subscriber in the deps group ([#6](https://github.com/Rolv-Apneseth/clipvault/pull/6))
- *(readme)* fix typo
