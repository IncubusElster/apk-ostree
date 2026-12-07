# apk-ostree

Atomic Alpine deployment management using APK, OSTree and OpenRC. The Rust workspace contains the CLI, daemon and compose implementation. Its initramfs patch and state-overlay service ship with the sources.

```sh
cargo test --locked -p apk-ostree
cargo build --locked --release -p apk-ostree
```

In the prepared Alcard Alpine aarch64 builder, set `ALCARD_APK_OSTREE_SOURCE` to the absolute path of this checkout. From the Alcard integration repository run `bash scripts/build-shell-apk.sh build apk-ostree` and `bash scripts/build-ostree-oci.sh build`. The first APK installs the CLI, D-Bus and OpenRC files, APK wrapper and daily job. The Alcard release-key package owns the Cardputer enrollment command. The second installs the optional native container helper and upstream notices. Both recipes are in [packaging/apk](packaging/apk).

The OCI recipe pins the bootc source archive by Git revision and SHA-512 and uses its Cargo.lock. It verifies the Alcard entry point and the export-options patch before building. The Alcard code uses GPL-3.0-or-later. The upstream ostree-ext code and its export-option changes retain the upstream MIT or Apache-2.0 terms. The helper package includes LICENSE-MIT and LICENSE-APACHE.

The [compose fixture](tools/fixtures/ostree-compose.sh) and [Alpine KVM guest test](tools/test-apk-ostree-kvm.py) require a disposable Alpine environment and built executables. Distribution images, board boot tests, channel publication and signing keys are managed by the integration project.
