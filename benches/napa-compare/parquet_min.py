"""Minimal Parquet reader (standard library only), enough for locus-tag-bench: the thrift
compact footer, v1 and v2 data pages, PLAIN and RLE_DICTIONARY byte arrays, codecs none,
snappy, gzip and zstd (Python 3.14 `compression.zstd`); flat or struct-nested, non-repeated columns."""
import struct, zlib, sys

class R:
    def __init__(s, b, p=0): s.b, s.p = b, p
    def byte(s):
        v = s.b[s.p]; s.p += 1; return v
    def varint(s):
        r = sh = 0
        while True:
            c = s.byte(); r |= (c & 0x7f) << sh; sh += 7
            if not c & 0x80: return r
    def zz(s):
        v = s.varint(); return (v >> 1) ^ -(v & 1)
    def val(s, t):
        if t == 1: return True
        if t == 2: return False
        if t == 3: v = s.b[s.p]; s.p += 1; return v
        if t in (4, 5, 6): return s.zz()
        if t == 7: v = struct.unpack_from('<d', s.b, s.p)[0]; s.p += 8; return v
        if t == 8:
            n = s.varint(); v = bytes(s.b[s.p:s.p+n]); s.p += n; return v
        if t in (9, 10):
            h = s.byte(); n = h >> 4; et = h & 15
            if n == 15: n = s.varint()
            if et in (1, 2):
                out = []
                for _ in range(n): out.append(s.byte() == 1)
                return out
            return [s.val(et) for _ in range(n)]
        if t == 11:
            n = s.varint()
            if n == 0: return {}
            kt = s.byte(); k, v = kt >> 4, kt & 15
            return {s.val(k): s.val(v) for _ in range(n)}
        if t == 12: return s.st()
        raise ValueError('thrift type %d' % t)
    def st(s):
        d = {}; last = 0
        while True:
            h = s.byte()
            if h == 0: return d
            dl = h >> 4; t = h & 15
            fid = last + dl if dl else s.zz()
            d[fid] = s.val(t); last = fid

def snappy(b):
    r = R(b); n = r.varint(); out = bytearray(); p = r.p
    while p < len(b):
        t = b[p]; p += 1; k = t & 3
        if k == 0:
            ln = t >> 2
            if ln >= 60:
                nb = ln - 59; ln = int.from_bytes(b[p:p+nb], 'little'); p += nb
            ln += 1; out += b[p:p+ln]; p += ln; continue
        if k == 1: ln = ((t >> 2) & 7) + 4; off = ((t >> 5) << 8) | b[p]; p += 1
        elif k == 2: ln = (t >> 2) + 1; off = int.from_bytes(b[p:p+2], 'little'); p += 2
        else: ln = (t >> 2) + 1; off = int.from_bytes(b[p:p+4], 'little'); p += 4
        st = len(out) - off
        if off >= ln: out += out[st:st+ln]
        else:
            for i in range(ln): out.append(out[st+i])
    assert len(out) == n
    return bytes(out)

def decomp(codec, b, usize):
    if codec == 0: return b
    if codec == 1: return snappy(b)
    if codec == 2: return zlib.decompress(b, 31)
    if codec == 6:
        import compression.zstd as z; return z.decompress(b)
    raise ValueError('codec %d' % codec)

def hybrid(b, p, end, bw, count):
    """RLE/bit-packed hybrid -> list of ints"""
    out = []; r = R(b, p); bpv = (bw + 7) // 8
    while len(out) < count and r.p < end:
        h = r.varint()
        if h & 1:
            g = h >> 1; nbytes = g * bw; chunk = int.from_bytes(b[r.p:r.p+nbytes], 'little'); r.p += nbytes
            m = (1 << bw) - 1
            for i in range(g * 8): out.append((chunk >> (i * bw)) & m)
        else:
            v = int.from_bytes(b[r.p:r.p+bpv], 'little') if bpv else 0; r.p += bpv
            out.extend([v] * (h >> 1))
    return out[:count]

class File:
    def __init__(s, path):
        s.f = open(path, 'rb'); s.f.seek(-8, 2); tail = s.f.read(8)
        assert tail[4:] == b'PAR1'; n = struct.unpack('<i', tail[:4])[0]
        s.f.seek(-8 - n, 2); s.meta = R(s.f.read(n)).st()
        s.schema = s.meta[2]
        # compute max def level per leaf path
        s.maxdef = {}; s._walk(0, [], 0, 0)
    def _walk(s, i, path, d, rep):
        el = s.schema[i]; name = el[4].decode(); nch = el.get(5, 0)
        rt = el.get(3, 0)  # 0 required 1 optional 2 repeated
        if i: path = path + [name]; d += 1 if rt != 0 else 0; rep += 1 if rt == 2 else 0
        j = i + 1
        for _ in range(nch): j = s._walk(j, path, d, rep)
        if not nch: s.maxdef['.'.join(path)] = (d, rep)
        return j
    def columns(s): return list(s.maxdef)
    def read(s, col):
        md, mr = s.maxdef[col]; assert mr == 0, 'repeated not supported'
        out = []
        for rg in s.meta[4]:
            for cc in rg[1]:
                cm = cc[3]
                if '.'.join(x.decode() for x in cm[3]) != col: continue
                codec = cm[4]; nvals = cm[5]
                start = cm.get(11) or cm[9]; s.f.seek(start); raw = s.f.read(cm[7])
                p = 0; dic = None; got = 0
                while got < nvals:
                    r = R(raw, p); ph = r.st(); p = r.p; cs = ph[3]; body = raw[p:p+cs]; p += cs
                    if ph[1] == 2:
                        d = decomp(codec, body, ph[2]); n = ph[7][1]; dic = plain_ba(d, 0, n)[0]; continue
                    if ph[1] == 0:
                        d = decomp(codec, body, ph[2]); h = ph[5]; n = h[1]; enc = h[2]; q = 0
                        if md:
                            ln = struct.unpack_from('<i', d, 0)[0]; defs = hybrid(d, 4, 4 + ln, md.bit_length(), n); q = 4 + ln
                        else: defs = [0] * n
                    elif ph[1] == 3:
                        h = ph[8]; n = h[1]; enc = h[4]; dl = h[5]; rl = h[6]
                        lv = body[:rl + dl]; rest = body[rl + dl:]
                        if h.get(7, True): rest = decomp(codec, rest, ph[2] - rl - dl)
                        defs = hybrid(lv, rl, rl + dl, md.bit_length(), n) if md else [0] * n
                        d = rest; q = 0
                    else: continue
                    nn = sum(1 for x in defs if x == md) if md else n
                    if enc == 0: vals, _ = plain_ba(d, q, nn)
                    elif enc in (2, 8):
                        bw = d[q]; idx = hybrid(d, q + 1, len(d), bw, nn); vals = [dic[i] for i in idx]
                    else: raise ValueError('encoding %d' % enc)
                    it = iter(vals)
                    for x in defs: out.append(next(it) if x == md else None)
                    got += n
        return out

def plain_ba(d, q, n):
    out = []
    for _ in range(n):
        ln = struct.unpack_from('<i', d, q)[0]; q += 4; out.append(bytes(d[q:q+ln])); q += ln
    return out, q

if __name__ == '__main__':
    f = File(sys.argv[1]); print(f.columns())
    for rg in f.meta[4]:
        for cc in rg[1]:
            cm = cc[3]; print('.'.join(x.decode() for x in cm[3]), 'codec', cm[4], 'n', cm[5], 'enc', cm[2])
