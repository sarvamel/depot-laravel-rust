# Rencana Upgrade Major Kripto (Presisi)

Dokumen ini adalah rencana eksekusi **upgrade major** dependensi kripto di `depot-laravel-rust` untuk menghilangkan deprecation API lama (`from_slice`/pola aead 0.5/hybrid-array 0.14) dan menyesuaikan kode secara menyeluruh.

> Status: **draft rencana** (belum dieksekusi). Saat ini repo dalam kondisi stabil: `cargo check` dan `cargo test` lulus dengan stack lama.

## 1) Tujuan

- Upgrade dependensi kripto ke jalur major terbaru yang ditargetkan.
- Menghilangkan warning deprecation terkait `from_slice` / API lama yang muncul di stack saat ini.
- Menjaga perilaku kriptografi dan format on-disk **tidak berubah** (kecuali jika ada kebutuhan kompatibilitas yang dinyatakan eksplisit).
- Semua test (`cargo test`) dan `cargo check` lulus setelah setiap tahap (atau setelah tahap akhir) dengan bukti command yang dicatat.

## 2) Non-tujuan

- Tidak mengubah format keyring/envelope/record di disk.
- Tidak menambah fitur baru.
- Tidak melakukan refactor besar di luar kebutuhan migrasi API kripto.

## 3) Baseline (kondisi sekarang)

- Lokasi: `/root/project/depot-laravel-rust`
- Verifikasi terakhir (sebelum rencana ini dieksekusi):
  - `cargo check` sukses.
  - `cargo test` sukses: 10 unit + 13 integration + 1 doctest (sesuai catatan pekerjaan sebelumnya).

Stack saat ini (dari `Cargo.toml`):

- `aes-siv = "0.7"`
- `chacha20poly1305 = "0.10"`
- Transitive relevan yang memicu warning: `aead 0.5`, `generic-array 0.14` (via rantai dependency).

File kode yang terlibat langsung:

- `src/services/envelope.rs` (ChaCha20-Poly1305 untuk seal/open record)
- `src/services/key.rs` (AES-256-SIV untuk enkripsi nama file deterministik)
- `src/services/keyring.rs` (ChaCha20-Poly1305 untuk wrap/unwrap master key)
- `Cargo.toml` dan `Cargo.lock` (lockfile akan berubah)

## 4) Target versi (upgrade major)

Target yang pernah dicoba dan perlu dirampungkan secara terencana:

- `aes-siv` → `0.8`
- `chacha20poly1305` → `0.11`
- `aead` line mengikuti transitive dari crate di atas (umumnya `0.6`) dan `hybrid-array` menggantikan pola `generic-array 0.14` di API terkait.

Catatan: versi exact bisa sedikit berubah saat eksekusi (sesuai resolver). Pastikan `cargo update -p ...` dan review `Cargo.lock` setelah update.

## 5) Dampak API yang perlu ditangani (ringkas, presisi)

### 5.1 ChaCha20Poly1305 / Nonce / Key (chacha20poly1305 0.11, aead 0.6)

Pola lama yang memicu deprecation:

- `Key::from_slice(&key[..])`
- `Nonce::from_slice(&nonce)` / `Nonce::from_slice(nonce_slice)`

Pola target umum (harus divalidasi dengan compile error aktual):

- `Key::try_from(slice_ref)` atau konversi via referensi `&[u8; N]` sesuai API `hybrid_array::Array` yang dipakai `aead 0.6`.
- `Nonce::try_from(slice_ref)` untuk slice, atau konstruksi dari array referensi/owned sesuai API baru.
- Perhatikan bentuk borrow: beberapa API mengharapkan `&Key`/`&Nonce` tertentu; error `expected &Array<...>, found Array<...>` atau sebaliknya menentukan apakah perlu `&` di callsite.

Tempat wajib diperiksa:

- `src/services/envelope.rs`: `seal()` dan `open()` (key 32B, nonce 12B).
- `src/services/keyring.rs`: `wrap_master()` dan `unwrap_master()` (key 32B dari `kek`, nonce 12B; `unwrap_master` menerima `nonce: &[u8]` lalu convert).

### 5.2 AES-256-SIV (aes-siv 0.8)

Pola lama:

- `cipher.encrypt(Nonce::from_slice(&nonce), plaintext_bytes)` dan `decrypt(Nonce::from_slice(&nonce), ciphertext_bytes)`

Pola target perlu disesuaikan dengan API `aes-siv 0.8`/`aead 0.6` (bisa berupa `Nonce::try_from(...)`, atau API yang menerima array referensi; pastikan tidak mengubah nonce tetap `[0_u8; 16]` seperti saat ini).

Tempat wajib diperiksa:

- `src/services/key.rs`: `name_for()` dan `key_for_name()` (nonce 16B, nilai `nonce = [0u8; 16]`).

### 5.3 Error handling

- Hindari perubahan makna error; jika konversi slice gagal, gunakan error yang sudah ada (`Error::Crypto`, `Error::Keyring`, `Error::WrongPassphrase` sesuai konteks) seperti pola sebelumnya.
- Jangan memakai `#[allow(deprecated)]` sebagai solusi.

## 6) Strategi eksekusi (bertahap, wajib verifikasi tiap tahap)

### Tahap A — Persiapan

1. Pastikan working tree bersih untuk file non-rencana (atau catat perubahan yang ada).
2. Buat branch kerja khusus upgrade (disarankan), contoh: `chore/upgrade-major-crypto`.
3. Catat baseline:
   - `cargo --version`
   - `cargo check`
   - `cargo test`

### Tahap B — Bump dependency

1. Ubah `Cargo.toml`:
   - `aes-siv = "0.8"`
   - `chacha20poly1305 = "0.11"`
2. Jalankan:
   - `cargo update -p aes-siv -p chacha20poly1305`
3. Review `Cargo.lock` (pastikan tidak ada downgrade tak terduga di crate kripto terkait).

### Tahap C — Migrasi kode (urutan disarankan)

1. `src/services/keyring.rs` (wrap/unwrap master)
2. `src/services/envelope.rs` (seal/open)
3. `src/services/key.rs` (AES-SIV name encryption)
4. Perbaiki warning/import yang tidak terpakai akibat refactor.

Setelah setiap sub-step (minimal setelah tiap file), jalankan:

- `cargo check`

### Tahap D — Verifikasi penuh

1. `cargo test`
2. (Opsional tapi disarankan) `cargo test --all-targets` jika ada target tambahan.
3. Pastikan tidak ada warning deprecation `from_slice` yang terkait API yang dimigrasikan (cek output `cargo check`/`cargo test`).

### Tahap E — Smoke test integrasi (disarankan)

- Jalankan uji manual singkat di proyek konsumsi yang relevan (mis. `idea`) hanya untuk memastikan tidak ada regresi runtime:
  - `cargo check` di proyek konsumsi
  - (jika feasible) operasi dasar create/open/put/get/verify

## 7) Kriteria selesai (Definition of Done)

- `Cargo.toml`/`Cargo.lock` menggunakan target versi major yang disepakati.
- Tidak ada penggunaan pola API lama yang memicu warning deprecation pada file yang dimigrasikan (atau warning tersisa didokumentasikan dengan alasan teknis kuat).
- `cargo check` sukses.
- `cargo test` sukses (unit + integration + doctest).
- Perubahan terdokumentasi di commit message/PR (ringkas: apa yang diupgrade dan dampak API).

## 8) Risiko dan mitigasi

- **Risiko:** perubahan perilaku kripto akibat API baru (nonce handling, trait bounds).  
  **Mitigasi:** tidak mengubah nilai/format input (nonce tetap random/zero sesuai kode lama), jalankan seluruh test suite + smoke test.
- **Risiko:** error borrow/type kompleks (`&Array` vs `Array`) memaksa refactor luas.  
  **Mitigasi:** ubah bertahap per file, pakai error compiler sebagai panduan, hindari “jalan pintas”.
- **Risiko:** dependency lain (mis. `aes-gcm` transitive) ikut berubah dan menambah noise.  
  **Mitigasi:** batasi `cargo update -p ...` ke paket yang diperlukan di tahap B; review `Cargo.lock`.

## 9) Rollback plan

Jika upgrade gagal total atau menimbulkan regresi tidak jelas:

- `git checkout -- Cargo.toml Cargo.lock src/services/envelope.rs src/services/key.rs src/services/keyring.rs`
- Jalankan `cargo check` dan `cargo test` untuk memastikan kembali ke baseline.

## 10) Catatan pelaksanaan (diisi saat eksekusi)

- Tanggal:
- Branch:
- Versi final di `Cargo.lock` (poin penting):
- Hasil `cargo check`:
- Hasil `cargo test`:
- Catatan masalah/solusi khusus: