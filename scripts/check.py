#!/usr/bin/env python3
"""Checks plugins.json: check.py [the file as it was before]

Every entry, or only those that differ from the older file: its files have the hashes it says, manifest
and entry agree, the module imports nothing but Wraithgrid's interface, and the commit is on the
repository's default branch or a tag (GitHub also serves a fork's commits under the parent's name).
Only the standard library; GITHUB_TOKEN is used when it is there."""

import hashlib
import json
import os
import re
import sys
import urllib.error
import urllib.request

MANIFEST, MODULE, SHOT = "wraithgrid-plugin.json", "plugin.wasm", "screenshot.png"
FILES = {MANIFEST: 256 * 1024, MODULE: 4 * 1024 * 1024, SHOT: 1_500_000}
IMPORT = ("wraithgrid_v1", "call", 0)


class Problem(Exception):
    pass


def get(url: str, most: int, headers: dict) -> bytes:
    request = urllib.request.Request(url, headers=headers)
    try:
        with urllib.request.urlopen(request, timeout=30) as r:
            data = r.read(most + 1)
    except urllib.error.HTTPError as e:
        raise Problem(f"{url}: {e.code}") from e
    except OSError as e:
        raise Problem(f"{url}: {e}") from e
    if len(data) > most:
        raise Problem(f"{url}: larger than {most} bytes")
    return data


def fetch(repo: str, commit: str, path: str, name: str) -> bytes:
    folder = f"{path}/" if path else ""
    url = f"https://raw.githubusercontent.com/{repo}/{commit}/{folder}{name}"
    return get(url, FILES[name], {})


def api(path: str):
    headers = {"Accept": "application/vnd.github+json"}
    if token := os.environ.get("GITHUB_TOKEN"):
        headers["Authorization"] = f"Bearer {token}"
    return json.loads(get(f"https://api.github.com/{path}", 20_000_000, headers))


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def imports(wasm: bytes) -> list:
    """The imports of a WebAssembly module: (module, name, kind); kind 0 is a function."""
    at = 8

    def number() -> int:
        nonlocal at
        value = shift = 0
        while True:
            byte = wasm[at]
            at += 1
            value |= (byte & 0x7F) << shift
            shift += 7
            if byte < 0x80:
                return value
            if shift > 35:
                raise Problem("plugin.wasm: a number is too long")

    def text() -> str:
        nonlocal at
        size = number()
        at += size
        return wasm[at - size : at].decode("utf-8")

    def limits() -> None:
        flags = number()
        number()
        if flags & 1:
            number()

    if wasm[:8] != b"\0asm\1\0\0\0":
        raise Problem("plugin.wasm is no WebAssembly module")
    found = []
    try:
        while at < len(wasm):
            section, size = wasm[at], 0
            at += 1
            size = number()
            end = at + size
            if section == 2:
                for _ in range(number()):
                    module, name, kind = text(), text(), wasm[at]
                    at += 1
                    found.append((module, name, kind))
                    if kind == 0:
                        number()
                    elif kind == 1:
                        at += 1
                        limits()
                    elif kind == 2:
                        limits()
                    elif kind == 3:
                        at += 2
                    else:
                        raise Problem("plugin.wasm: an import of an unknown kind")
            at = end
    except (IndexError, UnicodeDecodeError) as e:
        raise Problem("plugin.wasm is damaged") from e
    return found


def permissions(listed: list) -> set:
    out = set()
    for p in listed:
        if p["kind"] == "net":
            out |= {f"net {h}" for h in p["hosts"]}
        else:
            out.add(p["kind"])
    return out


def reads_and_sends(asked: set) -> bool:
    return any(p.startswith("net ") for p in asked) and any(p.endswith(".read") for p in asked)


def on_the_repository(repo: str, commit: str) -> bool:
    branch = api(f"repos/{repo}")["default_branch"]
    try:
        # "behind" or "identical": the branch has it.
        if api(f"repos/{repo}/compare/{branch}...{commit}")["status"] in ("behind", "identical"):
            return True
    except Problem:
        pass
    return any(t["commit"]["sha"] == commit for t in api(f"repos/{repo}/tags?per_page=100"))


def check(entry: dict, before: dict | None) -> list:
    """Raises Problem, or says what a person has to look at."""
    repo, commit, path = entry["repo"], entry["commit"], entry.get("path", "")
    if not re.fullmatch(r"[A-Za-z0-9-]{1,39}/[A-Za-z0-9._-]{1,100}", repo):
        raise Problem(f"{repo} is no owner/repository")
    if not re.fullmatch(r"[0-9a-f]{40}", commit):
        raise Problem("commit must be the full one, 40 characters")
    if path and not re.fullmatch(r"[a-z0-9-]+(/[a-z0-9-]+)*", path):
        raise Problem("path is lowercase letters, digits, - and /")
    files = entry["files"]
    if not {MANIFEST, MODULE} <= files.keys() <= FILES.keys():
        raise Problem(f"files are {MANIFEST}, {MODULE} and, if you like, {SHOT}")
    got = {name: fetch(repo, commit, path, name) for name in files}
    for name, data in got.items():
        if sha256(data) != files[name]:
            raise Problem(f"{name} has the hash {sha256(data)}")
    manifest = json.loads(got[MANIFEST])
    for key in ("id", "version"):
        if manifest[key] != entry[key]:
            raise Problem(f"the manifest's {key} is {manifest[key]}")
    asked = permissions(entry.get("permissions", []))
    if asked != permissions(manifest.get("permissions", [])):
        raise Problem("the manifest asks for other permissions")
    found = imports(got[MODULE])
    if any(i != IMPORT for i in found):
        raise Problem(f"plugin.wasm imports {found}")
    if SHOT in got and not got[SHOT].startswith(b"\x89PNG\r\n\x1a\n"):
        raise Problem(f"{SHOT} is no PNG")
    if not on_the_repository(repo, commit):
        raise Problem(f"{commit} is not on {repo}'s default branch and has no tag")
    notes = []
    old = permissions(before.get("permissions", [])) if before else set()
    if new := sorted(asked - old):
        notes.append(f"asks for {', '.join(new)}{' now' if before else ''}")
    if before and before["repo"] != repo:
        notes.append(f"moved from {before['repo']} to {repo}: is it the same author?")
    if reads_and_sends(asked):
        notes.append("reads and has a network: needs a SECOND REVIEWER")
    author = os.environ.get("PR_AUTHOR", "")
    if author and author.lower() != repo.split("/")[0].lower():
        notes.append(f"opened by {author}: an owner of {repo} has to approve it")
    return notes


def main() -> int:
    with open("plugins.json", encoding="utf-8") as f:
        now = json.load(f)
    before = {}
    if len(sys.argv) > 1:
        with open(sys.argv[1], encoding="utf-8") as f:
            before = {e["id"]: e for e in json.load(f)["plugins"]}
    bad = 0
    if now.get("format") != 1:
        print("✗ format must be 1")
        bad += 1
    ids = [e["id"] for e in now["plugins"]]
    for twice in sorted({i for i in ids if ids.count(i) > 1}):
        print(f"✗ {twice} is listed twice")
        bad += 1
    if ids != sorted(ids):
        print("✗ plugins are sorted by id")
        bad += 1
    for b in now.get("blocked", []):
        if not (b.get("id") and b.get("reason") and re.fullmatch(r"[0-9a-f]{64}", b.get("wasm", ""))):
            print(f"✗ blocked: {b}")
            bad += 1
    for entry in now["plugins"]:
        if before.get(entry["id"]) == entry:
            continue
        try:
            notes = check(entry, before.get(entry["id"]))
            print(f"✓ {entry['id']} {entry['version']}")
            for note in notes:
                print(f"  ! {note}")
        except (Problem, KeyError, TypeError, ValueError) as e:
            print(f"✗ {entry.get('id')}: {e if isinstance(e, Problem) else repr(e)}")
            bad += 1
    for gone in sorted(before.keys() - set(ids)):
        print(f"  ! {gone} is taken off the list")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
