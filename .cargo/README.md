# Build configuration for the CIA compiler workspace.
#
# On Android / Termux-derived environments the linker cannot find `-lunwind`
# as a shared library; the static archives ship in the toolchain prefix but
# are not on the default search path. These paths resolve that.
#
# `$PREFIX` is set by the environment. On a desktop Linux/macOS host none of
# this is needed and the file can be deleted.
#
# If `cargo check` fails with `ld.lld: error: unable to find library -lunwind`,
# build with:
#     RUSTFLAGS="-L $PREFIX/lib -L $PREFIX/aarch64-linux-android/lib" cargo build --workspace
