# opendal-service-persy

[![CI](https://github.com/opendal-contrib/opendal-service-persy/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-service-persy/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/opendal-service-persy.svg)](https://crates.io/crates/opendal-service-persy)
[![docs.rs](https://img.shields.io/docsrs/opendal-service-persy)](https://docs.rs/opendal-service-persy)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-service-persy/blob/main/LICENSE)

> **Note:** `opendal-service-persy` is independently developed and released
> outside the Apache Software Foundation (ASF) release process and is
> community-maintained under `opendal-contrib`. It is derived from Apache
> OpenDAL and is not an ASF project. The Apache OpenDAL PMC does not maintain, audit, endorse, provide user support, or handle security/CVE reports for this project. Apache OpenDAL, OpenDAL, and Apache are trademarks or registered trademarks of The Apache Software Foundation.

`opendal-service-persy` provides a storage backend backed by the Persy
transactional engine for applications built with `opendal-core`.

## Compatibility

| `opendal-service-persy` | `opendal-core` |
| --- | --- |
| `0.60.0` | `0.60.0` |

## Use with `opendal-core`

Add the split crates directly:

```shell
cargo add opendal-core opendal-service-persy
```

Pass a configured service builder to `Operator::new`:

```rust
use opendal_core::{Operator, OperatorRegistry, Result};
use opendal_service_persy::{register_persy_service, Persy};

fn build_operator(builder: Persy) -> Result<Operator> {
    Operator::new(builder)
}

fn register_for_uri() {
    register_persy_service(OperatorRegistry::get());
}

fn build_from_uri() -> Result<Operator> {
    register_persy_service(OperatorRegistry::get());
    Operator::from_uri("persy:///tmp/test.persy?segment=data&index=index")
}
```

`register_persy_service(OperatorRegistry::get())` registers the `persy` URI
scheme for `Operator::from_uri` and `Operator::via_iter`. Direct construction
through `Operator::new` does not require registration. After registration,
`Operator::from_uri` treats `persy:///tmp/test.persy` as the datafile path; the
`segment` and `index` query parameters configure the segment and index names.
Use `persy:///path/to/datafile` for local datafiles; URIs with a non-local host
are rejected unless an explicit `datafile` option supplies the path. Persy
requires the datafile's parent directory to already exist and does not create
it; create the directory before constructing the operator when needed.

## Testing

Run the unit, integration, and documentation tests with:

```shell
cargo test
```

Tests create isolated temporary Persy datafiles and remove them when they
finish. No external service or Apache OpenDAL checkout is required.

The sample settings in [`.env.example`](.env.example) can be exercised against
a newly created disposable datafile. The configured path's parent directory
must already exist, and the datafile must not already exist; the test refuses
to reuse an existing file.

```shell
(
  set -euo pipefail
  tmp="$(mktemp -d)" || exit 1
  trap 'rm -rf -- "$tmp"' EXIT
  OPENDAL_PERSY_DATAFILE="$tmp/test.persy" \
  OPENDAL_PERSY_SEGMENT=data \
  OPENDAL_PERSY_INDEX=index \
  cargo test --test transactions configured_store
)
```

The tests read `OPENDAL_PERSY_*` only from the process environment, never
load a `.env` file automatically, and remove only the temporary datafiles
they create.

## Documentation

- [Crate on crates.io](https://crates.io/crates/opendal-service-persy)
- [Rust API documentation](https://docs.rs/opendal-service-persy)
- [`opendal-core` 0.60.0 documentation](https://docs.rs/opendal-core/0.60.0/opendal_core/)

## License

`opendal-service-persy` is licensed under the Apache License, Version 2.0. See
[LICENSE](https://github.com/opendal-contrib/opendal-service-persy/blob/main/LICENSE)
and [NOTICE](https://github.com/opendal-contrib/opendal-service-persy/blob/main/NOTICE).
The Persy dependency is licensed separately under MPL-2.0.
