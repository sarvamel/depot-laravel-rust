# Rencana dan catatan implementasi depot

Dokumen ini mencatat keputusan desain, rencana kerja, dan status implementasi paket
`depot-laravel`.

Status: **terimplementasi di branch `feat/init-depot-package`**, seluruh quality gate lokal lulus.
Belum di-merge ke `main` dan belum dirilis ke crates.io.

## Status repository

- Repo dibuat dari template `sarvamel/everything-laravel-rust`:
  `sarvamel/depot-laravel-rust` (public).
- Clone lokal: `/root/project/depot-laravel-rust`.
- Branch kerja: `feat/init-depot-package`.
- Commit template: `7861454 Initial commit`; commit inisialisasi paket:
  `f39b585 chore: initialize depot package from template`.
- Sample template (greeting/route/model/migration), aset, Docker, dan job CI database sudah
  dihapus.

## Tujuan

Paket penyimpanan data berbasis file (tanpa database relasional) untuk Laravel for Rust.
Data disimpan terenkripsi di bawah direktori storage aplikasi, dengan API koleksi bertipe
dan filter closure.

## Identitas paket

| Item | Nilai |
|------|-------|
| Repo | `depot-laravel-rust` |
| Crate | `depot-laravel` |
| Lib | `depot_laravel` |
| Self name | `depot` |
| Path default data | `storage/app/database/depot` |
| Env path | `DEPOT_PATH` |
| Env passphrase | `DEPOT_PASSPHRASE` |
| Prefix command | `depot:*` |

## Keputusan desain (final)

| Concern | Keputusan |
|---------|-----------|
| Framework | `laravel-rust` 0.2.0, `default-features = false` |
| Bentuk penyimpanan | Flat (tanpa hierarki per key); satu file per record |
| Format isi | JSON (serde) lalu dienkripsi |
| API | `Collection<T>` + CRUD (`put`, `get`, `delete`, `contains`, `ids`, `all`, `count`) + `filter` closure Rust |
| Nama file | Deterministik: `base64url(AES-256-SIV(canonical_key)) + ".enc"` |
| Shard | 2 karakter pertama nama file terenkripsi |
| Enkripsi isi | X25519 ephemeral per record + HKDF-SHA256 + ChaCha20-Poly1305 |
| Enkripsi nama | AES-256-SIV deterministik, kunci terpisah dari kunci isi |
| Sumber kunci | Passphrase saat start aplikasi, di belakang trait `KeyProvider` |
| Keyring | Passphrase -> Argon2id (19 MiB, t=2, p=1) -> KEK -> membuka master key acak terbungkus |
| Subkey | HKDF-SHA256 dari master: kunci SIV nama dan seed X25519 isi |
| Proteksi memori | `zeroize`, `mlock` best effort, exclusion core dump best effort; batasan dicatat |
| Lock tulis | Lock advisory per shard |
| Ukuran record | Maksimum 16 MiB JSON (`MAX_RECORD_BYTES`) |
| Record rusak | `get`/`ids`/`all`/`filter` gagal keras; `depot:verify` melaporkan semua kegagalan |
| Playground | Tanpa database, session file, store sementara |

## Risiko dan batasan (jujur)

1. **Host compromise tidak tertutup penuh.** Passphrase dan master key hidup di proses host
   yang sama. Enkripsi melindungi data at-rest (disk/backup), bukan host yang sedang berjalan.
   Status: risiko diterima sadar; `KeyProvider` disiapkan agar kunci bisa datang dari KMS/HSM
   atau proses reader terpisah tanpa mengubah API publik.
2. **Kunci SIV nama ada di proses penulis.** Penulis dapat menghitung nama record; ini
   konsekuensi lookup O(1) tanpa index.
3. **Metadata bocor:** jumlah file, ukuran, waktu modifikasi, pola akses. Isi dan nama plaintext
   tidak bocor.
4. **Query adalah scan.** `filter` mendekripsi seluruh collection; tidak ada index sekunder.
5. **`rekey` hanya me-wrap ulang master key.** `key_id` tidak berubah dan record tidak
   dienkripsi ulang; rotasi kunci penuh belum diimplementasikan.
6. **Nama file case-sensitive.** Filesystem case-insensitive dapat menabrakkan dua nama; belum
   didukung/diuji.
7. **`mlock`, exclusion core dump, dan rekomendasi non-root adalah best effort**, bukan jaminan.
8. **RSA-1024 tidak dipakai.** Keputusan awal (RSA-1024) diganti X25519+AEAD karena tidak layak
   untuk sistem baru dan tidak bisa mengenkripsi payload besar secara langsung.

## Layout di disk

```text
storage/app/database/depot/
  .depot/
    keyring.json        # salt, parameter Argon2id, key_id, master terbungkus (0600)
    locks/<shard>.lock  # lock per shard
  q3/
    9f2c...zP.enc       # record terenkripsi (nama = SIV dari key kanonik)
  w8/
    1a4b...Qm.enc
```

Catatan:
- `.depot/` tidak bertabrakan dengan shard karena base64url tidak memakai awalan titik.
- Path data di-resolve dari base path aplikasi (`storage_path`), bukan current working directory.

## Kontrak key dan path

- Segmen key: 1 sampai 64 byte `[a-z0-9_-]`, satu segmen per collection dan per id, dipisah `/`.
- Tolak: string kosong, segmen kosong, `.`, `..`, NUL, byte kontrol, path absolut, traversal,
  uppercase, spasi.
- Key yang sama menghasilkan nama file yang sama (deterministik).
- AAD/canonical key binding: ciphertext terikat ke key kanonik; memindahkan record ke key lain
  gagal autentikasi.

## Envelope file (terimplementasi)

```text
magic "DEPOT1" | version u8 | alg u8 | key_id u16
ephemeral_pubkey [32] | nonce [12] | ciphertext | tag [16]
```

- AAD mengikat magic, versi, algoritme, `key_id`, dan key kanonik.
- `key_id` dibawa untuk mendukung rotasi di masa depan.

## Keyring (terimplementasi)

1. `depot:init` meminta passphrase dua kali dan membuat salt acak + parameter Argon2id.
2. Turunkan KEK dari passphrase; hasilkan master key acak.
3. Turunkan subkey terpisah lewat HKDF (info berbeda): kunci SIV nama dan seed X25519 isi.
4. Simpan master key terbungkus di `.depot/keyring.json` (permission `0600`).
5. Saat open: passphrase membuka master key; subkey diturunkan ke memori dan dibersihkan saat drop.
6. Passphrase salah: gagal autentikasi, tidak ada fallback plaintext.
7. `depot:rekey` hanya me-wrap ulang master key dengan passphrase baru.

## Perubahan terhadap template

Dibuang:
- `src/models.rs`, `src/http.rs`, `src/greeting.rs`
- `database/migrations/`, `resources/views/`, `public/`, `assets/`
- fitur DB (`sqlite/postgres/mysql`) dan dependency database di crate utama
- `docker-compose.yml`, `docker/`, job CI lintas DB, test template DB
- `build.rs`, `scripts/init-package.sh`, test template

Diganti/ditambah:
- modul `collection`, `store`, `key`, `envelope`, `keyring`, `key_provider`, `fsutil`, `mem`,
  `error`, `config`, `provider`, `console`
- test unit (`envelope`, `key`) dan integration (`tests/depot.rs`)
- playground tanpa DB

## Rencana kerja dan status

### Fase 1: Bersihkan template dan naikkan base — selesai
- `Cargo.toml` ke `laravel-rust` 0.2.0, `default-features = false`.
- Sample, fitur DB, Docker, dan job CI database dihapus.
- Crate utama tidak bergantung pada driver database.

### Fase 2: Keyring dan crypto primitives — selesai
- Trait `KeyProvider` dan `PassphraseKeyProvider`.
- Keyring init/open/rewrap passphrase.
- Derivasi subkey Argon2id + HKDF, wrapper zeroize.
- SIV naming dan envelope encrypt/decrypt.

### Fase 3: Storage engine — selesai
- Validasi key kanonik dan resolve path shard.
- Operasi atomik: put/get/delete/list keys by scan.
- Lock per shard.
- `Collection<T>` + filter closure.
- Command `depot:init`, `depot:rekey`, `depot:verify`.

### Fase 4: Integrasi laravel-rust — selesai
- `DepotConfig` (`DEPOT_PATH`, `DEPOT_PASSPHRASE`).
- `DepotServiceProvider` mendaftarkan config/command/service.
- README, docs usage/installation/introduction/releasing, CHANGELOG, SECURITY, CONTRIBUTING.

### Fase 5: Verifikasi — selesai (lokal)
- `cargo fmt --all -- --check`: lulus.
- `cargo clippy --workspace --all-targets -- -D warnings`: lulus.
- `cargo test --workspace --all-targets`: 26 test lulus (10 unit, 13 integration, 3 playground).
- `cargo test -p depot-laravel --doc`: lulus.
- `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p depot-laravel`: lulus.
- `cargo package -p depot-laravel --list`: 25 file, tanpa `docs/plan.md`, `target/`, `.env`,
  `playground/`.
- `cargo publish -p depot-laravel --dry-run`: paket terverifikasi; upload dibatalkan karena dry-run.

## Test yang ada

- Round-trip put/get, overwrite, delete, contains.
- Nama deterministik dan nama tidak memuat plaintext.
- Satu key = satu file, shard 2 karakter, tidak ada hierarki.
- Filter, `ids`, `all`, `count`.
- Tamper ciphertext/header -> gagal; `verify` melaporkan.
- AAD/key binding: record dipindah ke key lain -> gagal.
- Passphrase salah -> gagal; create ganda ditolak; store belum init dilaporkan.
- Rekey passphrase: data lama tetap terbaca, passphrase lama ditolak.
- Validasi key tidak aman.
- Permission `0600`/`0700` di Unix.
- Concurrency: 16 tulis paralel ke key sama menyisakan satu record valid.

## Item yang belum diputuskan / pekerjaan lanjutan

- Rotasi `key_id` dan re-encrypt seluruh record (bukan hanya rewrap passphrase).
- `KeyProvider` untuk KMS/HSM/reader process (interface sudah ada, implementasi belum).
- Dukungan filesystem case-insensitive.
- Index sekunder untuk query skala besar.
- Kebijakan retensi/secure erase (saat ini delete = hapus file, bukan secure erase).
- Publikasi crates.io dan merge ke `main` (menunggu keputusan operator).

## Bukti keputusan diskusi

Keputusan di dokumen ini berasal dari diskusi desain pada 2026-12-08, termasuk koreksi: path
default mengikuti konvensi `storage/app`, RSA-1024 tidak dipakai, model ancaman host-compromise
tidak ditutup oleh passphrase-in-memory saja, dan nama paket final `depot-laravel`.
