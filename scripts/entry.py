#!/usr/bin/env python3
"""Writes the catalog entry of a plugin: entry.py <owner/repo> <commit> [path]"""

import json
import sys

from check import FILES, MANIFEST, MODULE, Problem, fetch, sha256


def main() -> None:
    if len(sys.argv) not in (3, 4):
        sys.exit(__doc__)
    repo, commit = sys.argv[1:3]
    path = sys.argv[3].strip("/") if len(sys.argv) == 4 else ""
    files = {}
    for name in FILES:
        try:
            files[name] = fetch(repo, commit, path, name)
        except Problem:
            if name in (MANIFEST, MODULE):
                raise
    manifest = json.loads(files[MANIFEST])
    entry = {"id": manifest["id"], "repo": repo, "commit": commit}
    if path:
        entry["path"] = path
    entry["version"] = manifest["version"]
    entry["files"] = {name: sha256(data) for name, data in files.items()}
    entry["permissions"] = manifest.get("permissions", [])
    print(json.dumps(entry, indent=2))


if __name__ == "__main__":
    try:
        main()
    except Problem as e:
        sys.exit(str(e))
