# Apache OpenDAL™ Persy Service

[![CI](https://github.com/opendal-contrib/opendal-service-persy/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-service-persy/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-service-persy/blob/main/LICENSE)

> **Note:** This project is maintained by the Apache OpenDAL™ PMC as a community-supported out-of-tree component under `opendal-contrib`. It is developed and released independently outside the Apache Software Foundation (ASF) release process. Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software Foundation.

`opendal-service-persy` provides a storage backend backed by the Persy transactional
engine for applications built with Apache OpenDAL™.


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
```

`register_for_uri` is only needed for scheme-driven construction through
`Operator::from_uri` or `Operator::via_iter`.

Services that send HTTP requests also require an HTTP transport in
`OperationContext`. See the
[`opendal-core` composition example](https://crates.io/crates/opendal-core).

## Testing

Run the unit, integration, and documentation tests with:

```shell
cargo test
```

Tests create isolated temporary Persy datafiles and remove them when they
finish. No external service or Apache OpenDAL checkout is required.

The sample settings in [`.env.example`](.env.example) can be exercised against
a newly created disposable datafile. The configured path must not already
exist; the test refuses to reuse an existing file.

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

- [Service configuration and examples](https://opendal.apache.org/services/persy)
- [Rust API documentation](https://docs.rs/opendal-service-persy)
- [Apache OpenDAL documentation](https://opendal.apache.org/docs/)

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-service-persy/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-service-persy/blob/main/NOTICE).
