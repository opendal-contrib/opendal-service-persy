# Changelog

## Unreleased

### Added

- Expanded standalone usage documentation for `opendal-core` 0.60 with a complete `Operator::from_uri` example.
- Added integration coverage for URI construction, missing parent-directory rejection, and configured store settings from `OPENDAL_PERSY_*`.

### Fixed

- Clarified that `Persy::datafile` takes a datafile path whose parent directory must already exist.
- Documented that `persy://` URIs reject non-local hosts unless an explicit `datafile` option is provided.
