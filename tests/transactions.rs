// Licensed to the Apache Software Foundation (ASF) under one
// or more contributor license agreements.  See the NOTICE file
// distributed with this work for additional information
// regarding copyright ownership.  The ASF licenses this file
// to you under the Apache License, Version 2.0 (the
// "License"); you may not use this file except in compliance
// with the License.  You may obtain a copy of the License at
//
//   http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing,
// software distributed under the License is distributed on an
// "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
// KIND, either express or implied.  See the License for the
// specific language governing permissions and limitations
// under the License.

use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use opendal_core::Operator;
use opendal_core::OperatorRegistry;
use opendal_service_persy::Persy;
use opendal_service_persy::register_persy_service;

/// Temporary directory removed together with its contents when dropped.
struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);

        Self::create_in(&std::env::temp_dir(), "opendal-persy", &NEXT)
    }

    fn create_in(parent: &Path, prefix: &str, next: &AtomicU64) -> Self {
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!("{prefix}-{}-{index}", std::process::id()));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self { path },
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(err) => panic!("create temporary directory {}: {err}", path.display()),
            }
        }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[test]
fn temporary_directory_collision_preserves_existing_directory() {
    let parent = TempDir::new();
    let next = AtomicU64::new(0);
    let prefix = "opendal-persy-collision";
    let collision = parent
        .path()
        .join(format!("{prefix}-{}-0", std::process::id()));
    std::fs::create_dir(&collision).unwrap();

    let sentinel = collision.join("sentinel.txt");
    let existing_db = collision.join("existing.persy");
    std::fs::write(&sentinel, b"preserve-sentinel").unwrap();
    persy::Persy::create(&existing_db).unwrap();
    let sentinel_before = std::fs::read(&sentinel).unwrap();
    let db_before = std::fs::read(&existing_db).unwrap();

    let fresh = TempDir::create_in(parent.path(), prefix, &next);
    let fresh_path = fresh.path().to_path_buf();
    persy::Persy::create(fresh_path.join("owned.persy")).unwrap();
    drop(fresh);

    let sentinel_after = std::fs::read(&sentinel).ok();
    let db_after = std::fs::read(&existing_db).ok();
    assert_ne!(
        fresh_path,
        collision,
        "must not reuse a pre-existing temporary directory (sentinel_preserved={}, db_preserved={})",
        sentinel_after.is_some(),
        db_after.is_some()
    );
    assert!(
        !fresh_path.exists(),
        "fresh temporary directory must be removed"
    );
    assert_eq!(sentinel_after.as_deref(), Some(sentinel_before.as_slice()));
    assert_eq!(db_after.as_deref(), Some(db_before.as_slice()));
}

fn build_operator(datafile: &Path, segment: &str, index: &str) -> Operator {
    Operator::new(
        Persy::default()
            .datafile(datafile.to_str().expect("datafile path is UTF-8"))
            .segment(segment)
            .index(index),
    )
    .expect("build operator")
}

#[tokio::test]
async fn from_uri_requires_existing_parent_directory() {
    register_persy_service(OperatorRegistry::get());
    let dir = TempDir::new();

    let missing_parent = dir.path().join("missing").join("uri.persy");
    let missing_uri = format!(
        "persy://{}?segment=data&index=index",
        missing_parent.to_str().expect("datafile path is UTF-8")
    );
    let err = match Operator::from_uri(missing_uri.as_str()) {
        Ok(_) => panic!("missing parent directory must be rejected"),
        Err(err) => err,
    };
    assert_eq!(err.kind(), opendal_core::ErrorKind::ConfigInvalid);

    let datafile = dir.path().join("uri.persy");
    let uri = format!(
        "persy://{}?segment=data&index=index",
        datafile.to_str().expect("datafile path is UTF-8")
    );
    let op = Operator::from_uri(uri.as_str()).unwrap();
    op.write("uri", "value").await.unwrap();
    assert_eq!(op.read("uri").await.unwrap().to_vec(), b"value");
}

#[tokio::test]
async fn overwrite_replaces_record_instead_of_leaking() {
    let dir = TempDir::new();
    let datafile = dir.path().join("db.persy");
    let op = build_operator(&datafile, "data", "index");

    for round in 0..20 {
        op.write("k", format!("value-{round}")).await.unwrap();
    }
    assert_eq!(op.read("k").await.unwrap().to_vec(), b"value-19");

    drop(op);

    let persy = persy::OpenOptions::new().open(&datafile).unwrap();
    assert_eq!(persy.scan("data").unwrap().count(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn concurrent_delete_is_idempotent() {
    let dir = TempDir::new();
    let datafile = dir.path().join("db.persy");
    let op = Arc::new(build_operator(&datafile, "data", "index"));

    for round in 0..8 {
        op.write("k", format!("value-{round}")).await.unwrap();

        let mut deletes = Vec::new();
        for _ in 0..16 {
            let op = op.clone();
            deletes.push(tokio::spawn(async move { op.delete("k").await }));
        }
        for delete in deletes {
            delete.await.unwrap().unwrap();
        }
    }
}

#[tokio::test]
async fn build_initializes_new_segment_and_index_in_existing_datafile() {
    let dir = TempDir::new();
    let datafile = dir.path().join("db.persy");

    {
        let op = build_operator(&datafile, "s1", "i1");
        op.write("k", "value-1").await.unwrap();
        assert_eq!(op.read("k").await.unwrap().to_vec(), b"value-1");
    }

    {
        let op = build_operator(&datafile, "s2", "i2");
        op.write("k", "value-2").await.unwrap();
        assert_eq!(op.read("k").await.unwrap().to_vec(), b"value-2");
    }
}

/// A fresh Persy datafile created exclusively for one test.
///
/// The guard refuses pre-existing targets without opening them and removes only
/// the datafile it created when dropped.
struct DisposableDatafile {
    datafile: PathBuf,
    _temp_dir: Option<TempDir>,
}

impl DisposableDatafile {
    fn from_env() -> Result<Self, String> {
        match std::env::var_os("OPENDAL_PERSY_DATAFILE") {
            Some(path) => Self::claim(PathBuf::from(path), None),
            None => {
                let temp_dir = TempDir::new();
                let datafile = temp_dir.path().join("db.persy");
                Self::claim(datafile, Some(temp_dir))
            }
        }
    }

    fn claim(datafile: PathBuf, temp_dir: Option<TempDir>) -> Result<Self, String> {
        match std::fs::symlink_metadata(&datafile) {
            Ok(_) => {
                return Err(format!(
                    "refusing to use pre-existing datafile path {}",
                    datafile.display()
                ));
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => {
                return Err(format!(
                    "cannot verify datafile path {} is absent: {err}",
                    datafile.display()
                ));
            }
        }

        // The service builder opens with `create(true)`. Create the fresh
        // database with `create_new(true)` first so it is only created when
        // the path is absent, even if another writer races the check above.
        persy::Persy::create(&datafile).map_err(|err| {
            format!(
                "refusing to create disposable datafile {}: {err}",
                datafile.display()
            )
        })?;

        Ok(Self {
            datafile,
            _temp_dir: temp_dir,
        })
    }

    fn path(&self) -> &Path {
        &self.datafile
    }
}

impl Drop for DisposableDatafile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.datafile);
    }
}

#[test]
fn disposable_datafile_refuses_existing_target_without_modifying_it() {
    let dir = TempDir::new();
    let sentinel = dir.path().join("existing.persy");
    std::fs::write(&sentinel, b"sentinel").unwrap();

    let err = match DisposableDatafile::claim(sentinel.clone(), None) {
        Ok(_) => panic!("existing datafile must be refused"),
        Err(err) => err,
    };
    assert!(err.contains("pre-existing datafile path"), "{err}");
    assert_eq!(std::fs::read(&sentinel).unwrap(), b"sentinel");
}

#[tokio::test]
async fn configured_store_round_trip_uses_environment_settings() {
    let store = match DisposableDatafile::from_env() {
        Ok(store) => store,
        Err(err) => panic!("{err}"),
    };
    let datafile = store.path().to_path_buf();
    let segment = std::env::var("OPENDAL_PERSY_SEGMENT").unwrap_or_else(|_| "data".to_string());
    let index = std::env::var("OPENDAL_PERSY_INDEX").unwrap_or_else(|_| "index".to_string());

    static NEXT_KEY: AtomicU64 = AtomicU64::new(0);
    let key = format!(
        "configured-{}-{}",
        std::process::id(),
        NEXT_KEY.fetch_add(1, Ordering::Relaxed)
    );
    let value = b"configured-value".to_vec();

    let op = build_operator(&datafile, &segment, &index);
    op.write(&key, value.clone()).await.unwrap();
    assert_eq!(op.read(&key).await.unwrap().to_vec(), value);
    let metadata = op.stat(&key).await.unwrap();
    assert!(metadata.is_file());
    assert_eq!(metadata.content_length(), value.len() as u64);
    drop(op);

    {
        let persy = persy::OpenOptions::new().open(&datafile).unwrap();
        let mut ids = persy.get::<String, persy::PersyId>(&index, &key).unwrap();
        let id = ids.next().expect("configured index contains the record");
        assert!(ids.next().is_none());
        assert_eq!(persy.read(&segment, &id).unwrap(), Some(value.clone()));
    }

    let op = build_operator(&datafile, &segment, &index);
    assert_eq!(op.read(&key).await.unwrap().to_vec(), value);
    op.delete(&key).await.unwrap();
    assert_eq!(
        op.stat(&key)
            .await
            .expect_err("deleted record must be absent")
            .kind(),
        opendal_core::ErrorKind::NotFound
    );
    drop(op);
    drop(store);
}
