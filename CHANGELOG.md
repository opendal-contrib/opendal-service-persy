# Changelog

## Unreleased

### Added

- Documented standalone usage with `opendal-core` 0.60, including registering the `persy` URI scheme for `Operator::from_uri` and `Operator::via_iter`.
- Added integration coverage for URI construction, missing parent-directory rejection, and configured store settings from `OPENDAL_PERSY_*`.

### Fixed

- Clarified that `Persy::datafile` takes a datafile path whose parent directory must already exist.
- Documented that `persy://` URIs reject non-local hosts unless an explicit `datafile` option is provided.
