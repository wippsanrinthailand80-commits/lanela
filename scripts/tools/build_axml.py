#!/usr/bin/env python3
"""Generate a binary AndroidManifest.xml (AXML) without aapt2.

Emits the minimal manifest lanela's Android demo needs. Run with:
    python3 build_axml.py output.xml
"""
import struct
import sys

RES_STRING_POOL_TYPE = 0x0001
RES_XML_TYPE = 0x0003
RES_XML_START_NAMESPACE_TYPE = 0x0100
RES_XML_END_NAMESPACE_TYPE = 0x0101
RES_XML_START_ELEMENT_TYPE = 0x0102
RES_XML_END_ELEMENT_TYPE = 0x0103
RES_XML_RESOURCE_MAP_TYPE = 0x0180
UTF8_FLAG = 0x0000100

ANDROID_NS = "http://schemas.android.com/apk/res/android"

# android attr resource ids
ATTR = {
    "theme": 0x01010000,
    "label": 0x01010001,
    "name": 0x01010003,
    "hasCode": 0x0101000c,
    "allowBackup": 0x01010280,
    "exported": 0x01010010,
    "minSdkVersion": 0x0101020c,
    "versionCode": 0x0101021b,
    "versionName": 0x0101021c,
    "targetSdkVersion": 0x01010270,
}

TYPE_INT_DEC = 0x10
TYPE_STRING = 0x03
TYPE_INT_BOOLEAN = 0x12


class StringPool:
    def __init__(self):
        self.strings = []
        self.index = {}

    def add(self, s):
        if s not in self.index:
            self.index[s] = len(self.strings)
            self.strings.append(s)
        return self.index[s]

    def build(self):
        count = len(self.strings)
        offsets = []
        data = bytearray()
        for s in self.strings:
            offsets.append(len(data))
            enc = s.encode("utf-8")
            n = len(enc)
            data += struct.pack("<BB", len(s), n)
            data += enc
            data += b"\x00"
        header_size = 28
        strings_start = header_size + 4 * count
        size = strings_start + len(data)
        chunk = bytearray()
        chunk += struct.pack("<HHIIIIII", RES_STRING_POOL_TYPE, header_size, size,
                             count, 0, UTF8_FLAG, strings_start, 0)
        for off in offsets:
            chunk += struct.pack("<I", off)
        chunk += data
        return bytes(chunk)


def chunk(ctype, header_field, body):
    # The on-disk <HHI> header is always 8 bytes; `size` is the whole chunk.
    # `header_field` is the declared ResChunk_header.headerSize (16 for XML nodes).
    size = 8 + len(body)
    return struct.pack("<HHI", ctype, header_field, size) + body


def namespace_chunk(cprefix, curi, line, start=True):
    ctype = RES_XML_START_NAMESPACE_TYPE if start else RES_XML_END_NAMESPACE_TYPE
    return chunk(ctype, 16, struct.pack("<IIII", line, 0xFFFFFFFF, cprefix, curi))


def element_start(cname, ns, attrs, line):
    # attrs: list of (attr_ns, attr_name, value_type, value)
    body = struct.pack("<II", line, 0xFFFFFFFF)
    body += struct.pack("<II", ns, cname)
    # attributeStart, attributeSize, attributeCount, idIndex, classIndex, styleIndex
    body += struct.pack("<HHHHHH", 20, 20, len(attrs), 0, 0, 0)
    for (ans, aname, vtype, value) in attrs:
        body += struct.pack("<III", ans, aname, value if vtype == TYPE_STRING else 0xFFFFFFFF)
        if vtype == TYPE_STRING:
            body += struct.pack("<HBBI", 8, 0, TYPE_STRING, value)
        elif vtype == TYPE_INT_BOOLEAN:
            body += struct.pack("<HBBI", 8, 0, TYPE_INT_BOOLEAN, 1 if value else 0)
        else:
            body += struct.pack("<HBBI", 8, 0, vtype, value)
    return chunk(RES_XML_START_ELEMENT_TYPE, 16, body)


def element_end(cname, ns, line):
    return chunk(RES_XML_END_ELEMENT_TYPE, 16, struct.pack("<IIII", line, 0xFFFFFFFF, ns, cname))


def build_manifest():
    sp = StringPool()
    # Reserve indices in a stable order (insertion order matters for resource map).
    names = [
        "manifest", "application", "activity", "intent-filter", "action", "category", "uses-sdk",
        "package", "android", ANDROID_NS, "com.lanela.demo",
        "allowBackup", "label", "hasCode", "name", "exported",
        "minSdkVersion", "targetSdkVersion", "versionCode", "versionName",
        "lanela", ".MainActivity", "0.1", "android.intent.action.MAIN",
        "android.intent.category.LAUNCHER",
    ]
    idx = {n: sp.add(n) for n in names}

    # One entry per string in the pool; 0 for non-attribute strings.
    resource_map = b"".join(
        struct.pack("<I", ATTR.get(n, 0)) for n in names
    )
    resource_map_chunk = chunk(RES_XML_RESOURCE_MAP_TYPE, 8, resource_map)

    ns_start = namespace_chunk(idx["android"], idx[ANDROID_NS], 1, True)

    A = ANDROID_NS_IDX = idx[ANDROID_NS]
    def astr(name, value):
        return (A, idx[name], TYPE_STRING, idx[value])
    def abool(name, val):
        return (A, idx[name], TYPE_INT_BOOLEAN, val)
    def aint(name, val):
        return (A, idx[name], TYPE_INT_DEC, val)

    parts = []
    parts.append(element_start(idx["manifest"], 0xFFFFFFFF,
                               [(0xFFFFFFFF, idx["package"], TYPE_STRING, idx["com.lanela.demo"]),
                                aint("versionCode", 1), astr("versionName", "0.1")], 2))
    parts.append(element_start(idx["uses-sdk"], 0xFFFFFFFF,
                               [aint("minSdkVersion", 24), aint("targetSdkVersion", 34)], 3))
    parts.append(element_end(idx["uses-sdk"], 0xFFFFFFFF, 3))
    parts.append(element_start(idx["application"], 0xFFFFFFFF,
                               [abool("allowBackup", 1), astr("label", "lanela"), abool("hasCode", 1)], 4))
    parts.append(element_start(idx["activity"], 0xFFFFFFFF,
                               [astr("name", ".MainActivity"), abool("exported", 1)], 5))
    parts.append(element_start(idx["intent-filter"], 0xFFFFFFFF, [], 6))
    parts.append(element_start(idx["action"], 0xFFFFFFFF, [astr("name", "android.intent.action.MAIN")], 7))
    parts.append(element_end(idx["action"], 0xFFFFFFFF, 7))
    parts.append(element_start(idx["category"], 0xFFFFFFFF, [astr("name", "android.intent.category.LAUNCHER")], 8))
    parts.append(element_end(idx["category"], 0xFFFFFFFF, 8))
    parts.append(element_end(idx["intent-filter"], 0xFFFFFFFF, 6))
    parts.append(element_end(idx["activity"], 0xFFFFFFFF, 5))
    parts.append(element_end(idx["application"], 0xFFFFFFFF, 4))
    parts.append(element_end(idx["manifest"], 0xFFFFFFFF, 9))
    parts.append(namespace_chunk(idx["android"], idx[ANDROID_NS], 9, False))

    body = sp.build() + resource_map_chunk + ns_start + b"".join(parts)
    return struct.pack("<HHI", RES_XML_TYPE, 8, 8 + len(body)) + body


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "AndroidManifest.xml"
    with open(out, "wb") as f:
        f.write(build_manifest())
    print(f"wrote {out}")
