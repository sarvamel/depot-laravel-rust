# Security Policy

## Supported versions

The latest `0.2.x` release receives security fixes. Older releases may be asked to upgrade before a
fix is backported.

## Reporting a vulnerability

Please do not open a public issue for a security problem. Use the repository's **Security** tab and
choose **Report a vulnerability** so the report stays private. If private reporting is unavailable,
open an issue that asks for a private contact channel without including exploit details.

Include:

- the affected version or commit;
- the operating system and filesystem;
- the store configuration, with secrets removed;
- a minimal reproduction, if possible;
- the impact you believe the issue has.

You should receive an acknowledgement within a few days. Please allow time for a fix and a release
before disclosing the issue publicly.

## Scope

This policy covers the depot crate: key derivation, envelope encryption, name encryption, file
layout, locking, command handling, and permission behavior.

The documented limits in the README are not vulnerabilities by themselves. In particular, a host
that is already compromised while the store is open can read the passphrase and master key. Reports
about `laravel-rust` itself or third-party dependencies should go to the relevant upstream project
unless depot's wiring makes the issue worse.

## What to include for crypto reports

State which property failed: confidentiality, integrity, key binding, name determinism, or
authentication of the record location. A ciphertext that decrypts under the wrong canonical key,
or a keyring that opens with the wrong passphrase, is in scope.
