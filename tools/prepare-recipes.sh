#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Stage the same immutable inputs used by the distribution, without a
# second copy of either recipe. Require a new directory for generated files.
set -eu
aports=$(realpath "${1:?alcairn-aports checkout}")
dest=${2:?new destination}
here=$(cd "$(dirname "$0")/.." && pwd -P)
(cd "$here/packaging/apk/apk-ostree-oci" && sha512sum -c SHA512SUMS)
mkdir "$dest"
git -C "$aports" archive --format=tar -o "$(realpath "$dest")/recipes.tar" HEAD \
    prepare-sources.py alcairn/apk-ostree alcairn/apk-ostree-oci
tar -C "$dest" -xf "$dest/recipes.tar"
python3 "$dest/prepare-sources.py" "$(dirname "$here")"
