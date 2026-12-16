#!/bin/sh
# Copies one big file to the board in pieces (a long single copy once rebooted a board).
#
#   push_pieces.sh LOCAL_FILE HOST REMOTE_FILE [PIECE_MB]
#
# Each piece is read with dd, gzip-compressed on the fly, sent over its own ssh session
# and appended on the board; the whole file's sha256 is checked at the end. Stops at the
# first failure.
set -eu
SRC=$1; HOST=$2; DST=$3; MB=${4:-128}
size=$(stat -c %s "$SRC")
piece=$((MB * 1024 * 1024))
n=$(((size + piece - 1) / piece))
ssh -o BatchMode=yes "$HOST" "mkdir -p \"\$(dirname '$DST')\" && : > '$DST'"
i=0
while [ $i -lt $n ]; do
    dd if="$SRC" bs=1M skip=$((i * MB)) count=$MB status=none | gzip -1 \
        | ssh -o BatchMode=yes "$HOST" "gunzip >> '$DST'"
    i=$((i + 1))
done
want=$(sha256sum "$SRC" | cut -d' ' -f1)
have=$(ssh -o BatchMode=yes "$HOST" "sha256sum '$DST'" | cut -d' ' -f1)
[ "$want" = "$have" ] || { echo "sha256 mismatch for $DST: $have, want $want"; exit 1; }
echo "pushed $SRC -> $HOST:$DST ($n pieces, sha256 $want)"
