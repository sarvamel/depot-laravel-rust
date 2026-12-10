# Arsitektur depot-laravel-rust (ringkas)

Dokumen ini menjelaskan **apa** yang dilakukan tiap komponen utama dan **alur** utamanya. Bukan penjelasan baris-per-baris; fokus ke tujuan, data flow, dan invariants.

## Penempatan file

Satu file berisi satu implementasi. Direktori per tanggung jawab, dan `mod.rs` hanya mendeklarasikan
modul, tipe, dan re-export. Aturan lengkap ada di pack `laravel-rust` §10.2; ringkasnya:

- `services/store/`: `mod.rs` memuat tipe `Depot`, satu operasi publik per file (`create.rs`,
  `open.rs`, `put_bytes.rs`, `verify.rs`, dan seterusnya), helper privat yang dipakai beberapa operasi
  juga mendapat file sendiri (`path_for.rs`, `scan.rs`, `with_lock.rs`, `decrypt.rs`).
- `services/collection/`: satu metode publik per file (`put.rs`, `get.rs`, `filter.rs`, ...), plus
  `blocking.rs` dan `canonical.rs` sebagai helper.
- `services/keyring/`, `services/key/`, `services/envelope/`: pemisahan per fungsi kripto
  (`derive_kek.rs`, `wrap_master.rs`, `name_for.rs`, `seal.rs`, `open.rs`, ...).
- `console/`: satu `#[command]` per file. `provider.rs` di akar `src/`.
- `support/`: satu fungsi kecil per file di bawah concern directory (`fsutil/`, `mem/`, `paths/`).

## Struktur direktori

```text
src/
├── lib.rs
├── provider.rs
├── config.rs
├── error.rs
├── console/          init, rekey, verify, resolve, read_env
├── services/
│   ├── store/        Depot, satu operasi per file
│   ├── collection/   Collection<T>, satu metode per file
│   ├── keyring/      create, load, derive_kek, wrap/unwrap, keys
│   ├── key/          validate_key, name_for, key_for_name, siv_cipher
│   ├── envelope/     seal, open, derive_content_key, associated_data
│   └── key_provider/ KeyProvider, PassphraseKeyProvider
└── support/
    ├── fsutil/       dir private, atomic write, lock
    ├── mem/          Secret, harden_process
    └── paths/        resolve_path
```

## Ruang lingkup & komponen

- `src/services/store/` — API utama (`Depot`), path store, lock per-shard, tulis atomik, `verify`, `rekey`.
- `src/services/collection/` — `Collection<T>`: `put`, `get`, `delete`, `filter`, dan seterusnya.
- `src/services/keyring/` — Keyring di `<root>/.depot/keyring.json`: turunan KEK dari passphrase (Argon2id), wrap/unwrap master key (ChaCha20-Poly1305), turunan subkey (`siv`, seed X25519).
- `src/services/key/` — Validasi canonical key dan enkripsi nama file deterministik (AES-256-SIV + base64url).
- `src/services/envelope/` — Envelope per-record: X25519 ephemeral + HKDF-SHA256 + ChaCha20-Poly1305, header terstruktur; AAD adalah `depot-record-v1 || key_id_le || canonical_bytes` (mengikat konteks record).
- `src/services/key_provider/` — Abstraksi penyedia master key (`KeyProvider`), default `PassphraseKeyProvider`.
- `src/provider.rs` — Integrasi Laravel for Rust: `DepotServiceProvider`, membaca config/env (`DEPOT_PATH`, `DEPOT_PASSPHRASE`), mendaftarkan singleton `Depot`.
- `src/console/` — Perintah `depot:init`, `depot:rekey`, `depot:verify`.
- `src/support/fsutil/`, `src/support/mem/` — utilitas file (dir private, atomic write, lock) dan penyimpanan rahasia di memori (`Secret`, zeroize).
- `src/error.rs` — tipe error terpusat.

## Konsep data

- **Canonical key**: string seperti `users/01j9abc` (divalidasi ketat: format, panjang, segmen `[a-z0-9_-]`, max depth/segmen).
- **Nama file di disk**: hasil `AES-256-SIV(siv_key, canonical)` di-encode base64url (deterministik untuk key yang sama).
- **Record file**: envelope terenkripsi (bukan plaintext JSON di disk).
- **Keyring**: menyimpan master key yang dibungkus (wrapped) dengan KEK dari passphrase; tidak menyimpan passphrase.

## Alur 1 — Inisialisasi store (`Depot::create` / `depot:init`)

1. Pastikan root ada (dibuat jika perlu) dan direktori `.depot` dibuat dengan permission private (platform yang mendukung).
2. Buat keyring: generate `master` (32B), `salt` (16B), turunkan KEK via **Argon2id** (param default: m=19456 KiB, t=2, p=1), wrap master dengan **ChaCha20-Poly1305** (nonce random, AAD `depot-keyring-v1`), simpan `keyring.json`.
3. Turunkan subkey dari master:
   - `siv` (64B) via HKDF-SHA256, info `depot/siv-name/v1`
   - seed X25519 private (32B) via HKDF-SHA256, info `depot/x25519/v1` → public key
4. `Depot` menyimpan root + `Keys` (di memori, material sensitif dibungkus `Secret`).

Catatan: re-inisialisasi pada store yang sudah punya keyring → error `AlreadyInitialized`.

## Alur 2 — Membuka store (`Depot::open`)

1. Pastikan `<root>/.depot/keyring.json` ada.
2. Baca dan validasi metadata keyring (versi, `kdf`, param Argon2 dalam rentang aman, `key_id != 0`).
3. `KeyProvider` menghasilkan `master` (default: Argon2id dari passphrase + salt/param di file, lalu unwrap ChaCha20-Poly1305).
4. Turunkan `siv`, X25519 keypair, dan `key_id` sama seperti create → instance `Depot` siap.

Passphrase salah / unwrap gagal → error terkait (`WrongPassphrase` di path unwrap).

## Alur 3 — Menulis record (`put`)

1. Validasi canonical key (`services/key/`).
2. Serialisasi nilai ke JSON; batas ukuran setelah JSON dicek (`MAX_RECORD_BYTES`).
3. Tentukan path file: shard dari nama terenkripsi (mis. 2 karakter pertama nama base64url) di bawah root, nama file = `name_for(siv, canonical)`.
4. Ambil lock per-shard (`fs2`) untuk mencegah race write pada shard yang sama.
5. Buat envelope: `seal(keys, canonical, json_bytes)` (lihat Alur 5).
6. Tulis atomik: file temp di direktori yang sama → set permission private (di mana didukung) → rename ke path final.

## Alur 4 — Membaca record (`get`)

1. Validasi canonical key.
2. Hitung nama file terenkripsi dari canonical; baca file (jika tidak ada → `NotFound`).
3. `open(keys, canonical, bytes)` → plaintext JSON.
4. Deserialisasi ke tipe `T`.

## Alur 5 — Envelope record (`services/envelope/`)

**Seal (encrypt):**
- Generate ephemeral X25519 keypair; `shared = X25519(ephemeral_priv, recipient_pub)`.
- `content_key` (32B) = HKDF-SHA256 dari `shared`, info `depot/content/v1/ || ephemeral_pub || recipient_pub`.
- Nonce ChaCha20-Poly1305 12B random.
- AAD = `b"depot-record-v1" || key_id_le || canonical_bytes` (mengikat konteks).
- Header: `DEPOT1 | ver | alg | key_id | ephemeral_pub | nonce`.
- Output: `header || ChaCha20Poly1305_encrypt(content_key, nonce, plaintext, AAD)`.

**Open (decrypt):**
- Validasi magic/ver/alg, cek `key_id` cocok dengan store.
- Rekonstruksi shared secret dari `ephemeral_pub` di header + private key store; turunkan `content_key` sama; verifikasi AAD sama.
- Gagal auth/integritas/konteks → error (record rusak/salah kunci/salah key).

Sifat penting: tiap record memakai ephemeral X25519 (content key berbeda per seal), dan AAD mengikat canonical + `key_id` (memindahkan ciphertext ke konteks lain ditolak).

## Alur 6 — Nama file terenkripsi (`services/key/`)

- `name_for(siv, canonical)`: AES-256-SIV encrypt canonical → base64url tanpa padding. Nonce SIV diimplementasikan nol (deterministik). Hasil tidak memuat plaintext canonical secara terbaca.
- `key_for_name(...)`: kebalikan + validasi canonical hasil dekripsi.

## Alur 7 — Rekey (`Depot::rekey` / `depot:rekey`)

1. Buka keyring dengan passphrase lama (via `KeyProvider`/open).
2. Generate salt baru, turunkan KEK baru dari passphrase baru (Argon2id), wrap ulang `master` yang sama, tulis keyring atomik.
3. Record files **tidak diubah** (master tetap sama).

## Alur 8 — Verifikasi (`Depot::verify` / `depot:verify`)

- Iterasi file record yang valid, coba baca + decrypt setiap record (memakai keyring yang dibuka). Mengumpulkan error per file; mengembalikan laporan (`records`, `unreadable`, daftar error).

## Keamanan & batasan (singkat)

- Perlindungan utama: data at-rest terenkripsi; nama file disamarkan; integritas via AEAD.
- Kunci sensitif diupayakan disimpan di `Secret`/zeroize di mana diterapkan; perlindungan OS-level (mlock/core dump policy) bergantung implementasi support.
- Jika passphrase/master key bocor, data dapat dibaca oleh pemilik key tersebut.
- Bukan pengganti kontrol akses filesystem/ops secara keseluruhan; ini lapisan enkripsi pada format penyimpanan flat-file.

## Referensi kode cepat

- Envelope: `src/services/envelope/`
- Keyring/wrap/derive: `src/services/keyring/`
- Validasi + nama SIV: `src/services/key/`
- Operasi store & lock/atomic write: `src/services/store/`
- Provider Laravel: `src/provider.rs`
- CLI: `src/console/`
