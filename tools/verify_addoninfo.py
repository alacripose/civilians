#!/usr/bin/env python3
"""Verify a family verified_addoninfo record.

The record is Source KeyValues 1 text with a VerifiedAddonInfo root block. The
canonical record is the sorted-key compact JSON of the root fields other than
record_digest and signatures. BLAKE3 covers those canonical bytes. Two distinct
Ed25519 keys sign the same bytes: the publisher account key and the store key.
"""
from __future__ import annotations

import base64
import hashlib
import json
import pathlib
import sys

import blake3

P = 2 ** 255 - 19
L = 2 ** 252 + 27742317777372353535851937790883648493
D = -121665 * pow(121666, P - 2, P) % P
I = pow(2, (P - 1) // 4, P)
BY = 4 * pow(5, P - 2, P) % P


def xrecover(y: int) -> int:
    xx = (y * y - 1) * pow(D * y * y + 1, P - 2, P) % P
    x = pow(xx, (P + 3) // 8, P)
    if (x * x - xx) % P != 0:
        x = x * I % P
    if x % 2 != 0:
        x = P - x
    return x


BASE = (xrecover(BY), BY)


def edwards(point: tuple, other: tuple) -> tuple:
    x1, y1 = point
    x2, y2 = other
    x3 = (x1 * y2 + x2 * y1) * pow(1 + D * x1 * x2 * y1 * y2, P - 2, P) % P
    y3 = (y1 * y2 + x1 * x2) * pow(1 - D * x1 * x2 * y1 * y2, P - 2, P) % P
    return x3, y3


def scalarmult(point: tuple, scalar: int) -> tuple:
    result = (0, 1)
    addend = point
    while scalar:
        if scalar & 1:
            result = edwards(result, addend)
        addend = edwards(addend, addend)
        scalar >>= 1
    return result


def encodepoint(point: tuple) -> bytes:
    x, y = point
    return (y | ((x & 1) << 255)).to_bytes(32, "little")


def decodepoint(data: bytes) -> tuple:
    if len(data) != 32:
        raise ValueError("bad point length")
    y = int.from_bytes(data, "little") & ((1 << 255) - 1)
    x = xrecover(y)
    if (x & 1) != (data[31] >> 7):
        x = P - x
    point = (x, y)
    if (-x * x + y * y - 1 - D * x * x * y * y) % P != 0:
        raise ValueError("point not on curve")
    return point


def secret_scalar(seed: bytes) -> tuple:
    digest = hashlib.sha512(seed).digest()
    scalar = 2 ** 254 + sum(2 ** index * ((digest[index // 8] >> (index % 8)) & 1) for index in range(3, 254))
    return scalar, digest


def ed25519_public(seed: bytes) -> bytes:
    scalar, _ = secret_scalar(seed)
    return encodepoint(scalarmult(BASE, scalar))


def ed25519_sign(seed: bytes, message: bytes) -> bytes:
    scalar, digest = secret_scalar(seed)
    public = encodepoint(scalarmult(BASE, scalar))
    nonce = int.from_bytes(hashlib.sha512(digest[32:] + message).digest(), "little") % L
    point = encodepoint(scalarmult(BASE, nonce))
    challenge = int.from_bytes(hashlib.sha512(point + public + message).digest(), "little") % L
    return point + ((nonce + challenge * scalar) % L).to_bytes(32, "little")


def ed25519_verify(public: bytes, message: bytes, signature: bytes) -> bool:
    if len(public) != 32 or len(signature) != 64:
        return False
    scalar = int.from_bytes(signature[32:], "little")
    if scalar >= L:
        return False
    try:
        left = scalarmult(BASE, scalar)
        right = edwards(decodepoint(signature[:32]), scalarmult(decodepoint(public), int.from_bytes(hashlib.sha512(signature[:32] + public + message).digest(), "little") % L))
    except ValueError:
        return False
    return left == right

REQUIRED_FIELDS = (
    "record_version",
    "schema",
    "publisher_account",
    "publisher_key",
    "store_key",
    "game",
    "addon",
    "created_at",
    "signature_domain",
    "assets",
    "record_digest",
    "signatures",
)
ASSET_FIELDS = (
    "path",
    "asset_digest",
    "maker_account",
    "licence",
    "tools_used",
    "tool_roles",
    "ai_use",
    "ai_provider",
    "human_attestation",
)
ALLOWED_AI_USE = ("none", "check-edit-human-asset")
ALLOWED_ATTESTATION = ("human-built", "human-built-with-ai-check-edit")


def tokens(text: str) -> list:
    out = []
    index, size = 0, len(text)
    while index < size:
        char = text[index]
        if char.isspace():
            index += 1
            continue
        if char == "/" and index + 1 < size and text[index + 1] == "/":
            end = text.find("\n", index)
            index = size if end < 0 else end + 1
            continue
        if char in "{}":
            out.append(char)
            index += 1
            continue
        if char == '"':
            index += 1
            buf = []
            while index < size:
                if text[index] == "\\" and index + 1 < size:
                    buf.append(text[index + 1])
                    index += 2
                    continue
                if text[index] == '"':
                    index += 1
                    break
                buf.append(text[index])
                index += 1
            else:
                raise ValueError("unterminated string")
            out.append(("s", "".join(buf)))
            continue
        end = index
        while end < size and not text[end].isspace() and text[end] not in '{}"':
            end += 1
        out.append(("s", text[index:end]))
        index = end
    return out


def parse_block(toks: list, index: int) -> tuple:
    obj = {}
    while index < len(toks):
        token = toks[index]
        if token == "}":
            return obj, index + 1
        if token == "{":
            raise ValueError("block without key")
        key = token[1]
        index += 1
        if index >= len(toks):
            raise ValueError("value missing for " + key)
        if toks[index] == "{":
            value, index = parse_block(toks, index + 1)
        elif toks[index] == "}":
            raise ValueError("value missing for " + key)
        else:
            value = toks[index][1]
            index += 1
        obj[key] = value
    raise ValueError("unclosed block")


def parse(text: str) -> dict:
    toks = tokens(text)
    if len(toks) < 3 or not isinstance(toks[0], tuple) or toks[1] != "{":
        raise ValueError("root block missing")
    body, index = parse_block(toks, 2)
    if index != len(toks):
        raise ValueError("trailing tokens")
    return {toks[0][1]: body}


def canonical_record(document: dict) -> dict:
    root = document.get("VerifiedAddonInfo")
    if not isinstance(root, dict):
        raise ValueError("VerifiedAddonInfo root missing")
    record = {}
    for key, value in root.items():
        if key in ("record_digest", "signatures"):
            continue
        record[key] = value
    return record


def canonical_bytes(record: dict) -> bytes:
    return json.dumps(record, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def check(document: dict) -> dict:
    root = document.get("VerifiedAddonInfo")
    if not isinstance(root, dict):
        return {"held": False, "refusal": "addoninfo-root-absent"}
    for field in REQUIRED_FIELDS:
        if field not in root:
            return {"held": False, "refusal": "addoninfo-field-absent", "field": field}
    if root.get("record_version") != "1" or root.get("schema") != "family.verified-addoninfo/1":
        return {"held": False, "refusal": "addoninfo-version-refused"}
    if root.get("signature_domain") != "family.verified-addoninfo/1":
        return {"held": False, "refusal": "addoninfo-domain-refused"}
    assets = root.get("assets")
    if not isinstance(assets, dict) or "asset" not in assets:
        return {"held": False, "refusal": "addoninfo-assets-absent"}
    asset_rows = assets["asset"]
    if isinstance(asset_rows, dict):
        asset_rows = [asset_rows]
    if not isinstance(asset_rows, list) or not asset_rows:
        return {"held": False, "refusal": "addoninfo-assets-absent"}
    for row in asset_rows:
        if not isinstance(row, dict):
            return {"held": False, "refusal": "addoninfo-asset-malformed"}
        for field in ASSET_FIELDS:
            if not str(row.get(field, "")).strip():
                return {"held": False, "refusal": "addoninfo-asset-field-absent", "field": field}
        if row.get("ai_use") not in ALLOWED_AI_USE:
            return {"held": False, "refusal": "addoninfo-ai-use-refused", "ai_use": row.get("ai_use")}
        if row.get("human_attestation") not in ALLOWED_ATTESTATION:
            return {"held": False, "refusal": "addoninfo-attestation-refused", "human_attestation": row.get("human_attestation")}
        path = str(row.get("path", ""))
        if path.startswith("/") or ".." in path.split("/"):
            return {"held": False, "refusal": "addoninfo-asset-path-refused", "path": path}
        if not str(row.get("asset_digest", "")).startswith("blake3:"):
            return {"held": False, "refusal": "addoninfo-asset-digest-refused", "path": path}
    record = canonical_record(document)
    body = canonical_bytes(record)
    digest = "blake3:" + blake3.blake3(body).hexdigest()
    if root.get("record_digest") != digest:
        return {"held": False, "refusal": "digest-mismatch", "expected": digest, "recorded": root.get("record_digest")}
    signatures = root.get("signatures")
    if not isinstance(signatures, dict):
        return {"held": False, "refusal": "signature-absent"}
    publisher_sig = str(signatures.get("publisher", ""))
    store_sig = str(signatures.get("store", ""))
    if not publisher_sig or not store_sig:
        return {"held": False, "refusal": "signature-absent"}
    try:
        publisher_key = base64.b64decode(str(root["publisher_key"]), validate=True)
        store_key = base64.b64decode(str(root["store_key"]), validate=True)
        publisher_bytes = base64.b64decode(publisher_sig, validate=True)
        store_bytes = base64.b64decode(store_sig, validate=True)
    except Exception:
        return {"held": False, "refusal": "signature-malformed"}
    if len(publisher_key) != 32 or len(store_key) != 32:
        return {"held": False, "refusal": "signature-malformed"}
    if publisher_key == store_key:
        return {"held": False, "refusal": "signature-not-dual"}
    if not ed25519_verify(publisher_key, body, publisher_bytes) or not ed25519_verify(store_key, body, store_bytes):
        return {"held": False, "refusal": "signature-invalid"}
    return {"held": True, "refusal": None, "digest": digest, "publisher_key": root["publisher_key"],
            "store_key": root["store_key"], "assets": len(asset_rows), "signers": 2}


def main(argv: list[str] | None = None) -> int:
    args = list(sys.argv[1:] if argv is None else argv)
    if len(args) != 1:
        print("usage: verify_addoninfo.py <verified_addoninfo file>")
        return 2
    path = pathlib.Path(args[0])
    try:
        document = parse(path.read_text(encoding="utf-8"))
    except Exception as error:
        print(json.dumps({"held": False, "refusal": "addoninfo-malformed", "detail": str(error)}))
        return 1
    result = check(document)
    print(json.dumps(result, indent=2, sort_keys=True))
    return 0 if result.get("held") else 1


if __name__ == "__main__":
    raise SystemExit(main())
