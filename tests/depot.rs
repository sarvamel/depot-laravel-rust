//! Integration tests for the public depot API.

use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use depot_laravel::{Depot, Error};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tempfile::TempDir;

const PASSPHRASE: &str = "correct horse battery staple";

fn create() -> (TempDir, Depot) {
    let directory = tempfile::tempdir().expect("temp dir");

    let depot = Depot::create(directory.path(), PASSPHRASE).expect("create store");

    (directory, depot)
}

fn record_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();

    for shard in fs::read_dir(root).expect("read root") {
        let shard = shard.expect("shard entry");
        let shard_path = shard.path();

        if !shard.file_type().expect("shard type").is_dir() {
            continue;
        }

        let shard_name = shard.file_name().to_string_lossy().into_owned();

        if shard_name == ".depot" {
            continue;
        }

        for file in fs::read_dir(&shard_path).expect("read shard") {
            let file = file.expect("record entry");

            if file.file_name().to_string_lossy().ends_with(".enc") {
                files.push(file.path());
            }
        }
    }

    files.sort();
    files
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
struct User {
    name: String,
    active: bool,
}

#[tokio::test]
async fn records_round_trip() {
    let (directory, depot) = create();
    let users = depot.collection::<User>("users");
    let user = User {
        name: "Kucing Oren".into(),
        active: true,
    };

    users.put("01j9abc", &user).await.expect("put");

    assert_eq!(users.get("01j9abc").await.expect("get"), Some(user));
    assert!(users.contains("01j9abc").await.expect("contains"));
    assert_eq!(users.get("missing").await.expect("missing"), None);

    let other = User {
        name: "Kucing Hitam".into(),
        active: false,
    };

    users.put("01j9abc", &other).await.expect("overwrite");

    assert_eq!(users.get("01j9abc").await.expect("get"), Some(other));
    assert!(users.delete("01j9abc").await.expect("delete"));
    assert!(!users.delete("01j9abc").await.expect("delete missing"));
    assert_eq!(users.get("01j9abc").await.expect("get deleted"), None);

    drop(directory);
}

#[tokio::test]
async fn a_key_maps_to_one_file_and_the_name_hides_it() {
    let (_directory, depot) = create();
    let users = depot.collection::<Value>("users");
    let value = json!({ "name": "kucing" });

    users.put("01j9abc", &value).await.expect("put");
    users.put("01j9abc", &value).await.expect("put again");

    let files = record_files(depot.path());

    assert_eq!(files.len(), 1);

    let name = files[0].file_name().expect("file name").to_string_lossy();

    assert!(name.ends_with(".enc"));
    assert!(!name.contains("users"));
    assert!(!name.contains("01j9abc"));

    let shard = files[0]
        .parent()
        .and_then(Path::file_name)
        .expect("shard")
        .to_string_lossy();

    assert_eq!(shard.len(), 2);
    assert!(name.starts_with(shard.as_ref()));
    assert!(!files[0].parent().expect("parent").join("nested").exists());
}

#[tokio::test]
async fn collections_filter_and_list_ids() {
    let (_directory, depot) = create();
    let users = depot.collection::<User>("users");

    for (id, name, active) in [("a", "Ana", true), ("b", "Budi", false), ("c", "Citra", true)] {
        users
            .put(
                id,
                &User {
                    name: name.into(),
                    active,
                },
            )
            .await
            .expect("put");
    }

    let ids: HashSet<_> = users.ids().await.expect("ids").into_iter().collect();

    assert_eq!(ids, HashSet::from(["a".to_owned(), "b".to_owned(), "c".to_owned()]));
    assert_eq!(users.count().await.expect("count"), 3);

    let active: HashSet<_> = users
        .filter(|user| user.active)
        .await
        .expect("filter")
        .into_iter()
        .map(|user| user.name)
        .collect();

    assert_eq!(active, HashSet::from(["Ana".to_owned(), "Citra".to_owned()]));

    let all = users.all().await.expect("all");

    assert_eq!(all.len(), 3);
}

#[tokio::test]
async fn an_uninitialized_store_is_reported() {
    let directory = tempfile::tempdir().expect("temp dir");

    assert!(matches!(
        Depot::open_with_passphrase(directory.path(), PASSPHRASE),
        Err(Error::NotInitialized(_))
    ));
}

#[tokio::test]
async fn creating_twice_is_rejected() {
    let directory = tempfile::tempdir().expect("temp dir");

    Depot::create(directory.path(), PASSPHRASE).expect("first create");

    assert!(matches!(
        Depot::create(directory.path(), PASSPHRASE),
        Err(Error::AlreadyInitialized(_))
    ));
}

#[tokio::test]
async fn a_wrong_passphrase_is_rejected() {
    let (_directory, depot) = create();
    let path = depot.path().to_path_buf();

    assert!(matches!(
        Depot::open_with_passphrase(&path, "not the passphrase"),
        Err(Error::WrongPassphrase)
    ));
}

#[tokio::test]
async fn rekeying_keeps_records_readable() {
    let (_directory, depot) = create();
    let users = depot.collection::<User>("users");
    let user = User {
        name: "Kucing".into(),
        active: true,
    };

    users.put("a", &user).await.expect("put");

    let path = depot.path().to_path_buf();

    Depot::rekey(&path, PASSPHRASE, "a new passphrase").expect("rekey");

    assert!(matches!(
        Depot::open_with_passphrase(&path, PASSPHRASE),
        Err(Error::WrongPassphrase)
    ));

    let reopened = Depot::open_with_passphrase(&path, "a new passphrase").expect("open");
    let users = reopened.collection::<User>("users");

    assert_eq!(users.get("a").await.expect("get"), Some(user));
}

#[tokio::test]
async fn a_tampered_record_fails_to_decrypt_and_verify_reports_it() {
    let (_directory, depot) = create();
    let users = depot.collection::<Value>("users");

    users.put("a", &json!({ "name": "kucing" })).await.expect("put");

    let file = record_files(depot.path()).pop().expect("record");
    let mut bytes = fs::read(&file).expect("read record");
    let last = bytes.len() - 1;
    bytes[last] ^= 0x01;
    fs::write(&file, bytes).expect("write record");

    assert!(users.get("a").await.is_err());

    let report = depot.verify().expect("verify");

    assert_eq!(report.records, 0);
    assert_eq!(report.unreadable, 1);
    assert!(!report.is_ok());
}

#[tokio::test]
async fn a_record_moved_to_another_key_fails() {
    let (_directory, depot) = create();
    let users = depot.collection::<Value>("users");

    users.put("a", &json!({ "name": "a" })).await.expect("put a");
    let first = record_files(depot.path()).pop().expect("a file");

    users.put("b", &json!({ "name": "b" })).await.expect("put b");
    let second = record_files(depot.path())
        .into_iter()
        .find(|path| path != &first)
        .expect("b file");

    fs::copy(&first, &second).expect("move a over b");

    assert!(users.get("b").await.is_err());
}

#[tokio::test]
async fn unsafe_keys_are_rejected() {
    let (_directory, depot) = create();
    let users = depot.collection::<Value>("users");

    for id in ["", "A", "a/b", "..", "a b"] {
        let error = users.put(id, &json!({})).await.expect_err("id must fail");

        assert!(matches!(error, Error::InvalidKey(_)), "{id:?} gave {error:?}");
    }

    let invalid = depot.collection::<Value>("Users");
    let error = invalid.put("a", &json!({})).await.expect_err("collection must fail");

    assert!(matches!(error, Error::InvalidKey(_)));
}

#[tokio::test]
async fn a_clean_store_verifies() {
    let (_directory, depot) = create();
    let users = depot.collection::<Value>("users");

    users.put("a", &json!({ "name": "a" })).await.expect("put");
    users.put("b", &json!({ "name": "b" })).await.expect("put");

    let report = depot.verify().expect("verify");

    assert_eq!(report.records, 2);
    assert_eq!(report.unreadable, 0);
    assert!(report.is_ok());
    assert!(report.errors.is_empty());
}

#[cfg(unix)]
#[tokio::test]
async fn keys_and_records_are_owner_only() {
    use std::os::unix::fs::PermissionsExt;

    let (_directory, depot) = create();
    let users = depot.collection::<Value>("users");

    users.put("a", &json!({ "name": "a" })).await.expect("put");

    let keyring = depot.path().join(".depot").join("keyring.json");
    let record = record_files(depot.path()).pop().expect("record");

    for path in [&keyring, &record] {
        let mode = fs::metadata(path).expect("metadata").permissions().mode() & 0o777;

        assert_eq!(mode, 0o600, "{} has mode {mode:o}", path.display());
    }

    let shard = record.parent().expect("shard");
    let mode = fs::metadata(shard).expect("shard metadata").permissions().mode() & 0o777;

    assert_eq!(mode, 0o700, "{} has mode {mode:o}", shard.display());
}

#[tokio::test]
async fn concurrent_writes_to_one_key_leave_a_valid_record() {
    let (_directory, depot) = create();
    let users = depot.collection::<Value>("users");
    let mut tasks = Vec::new();

    for number in 0..16 {
        let users = users.clone();

        tasks.push(tokio::spawn(async move {
            users.put("same", &json!({ "number": number })).await
        }));
    }

    for task in tasks {
        task.await.expect("task").expect("put");
    }

    let value = users.get("same").await.expect("get").expect("record");

    assert!(value.get("number").and_then(Value::as_u64).is_some());
    assert_eq!(record_files(depot.path()).len(), 1);
}
