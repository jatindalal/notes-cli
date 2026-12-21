#!/bin/bash

set -euox pipefail

mkdir -p build

CC="${CC:-clang}"
CFLAGS="${CFLAGS:--fPIC -g}"
SQLITE_FLAGS="${SQLITE_FLAGS:-}"
SQLITE_LIBS="${SQLITE_LIBS:--lsqlite3}"

case $(uname -s) in
    Linux)
        echo "Building for linux..."
        EXT=so
        INSTALL_NAME=""
    ;;
    Darwin)
        echo "Building for mac..."
        EXT=dylib
        INSTALL_NAME=""
    ;;
    *)
        echo "unsupported"
    ;;
esac


$CC $CFLAGS -c notes.c -o build/notes.o
$CC $CFLAGS main.c build/notes.o -o build/notes $SQLITE_LIBS
$CC $CFLAGS $SQLITE_FLAGS -shared build/notes.o -o build/libnotes.$EXT $SQLITE_LIBS
