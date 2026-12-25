# Listing a plugin

Open a pull request that adds your plugin to `plugins.json`, or changes its entry for a new version.

```json
{
  "id": "ci-watch",
  "repo": "octo/ci-watch",
  "commit": "<the full commit>",
  "path": "",
  "version": "1.2.0",
  "files": {
    "wraithgrid-plugin.json": "<sha256>",
    "plugin.wasm": "<sha256>",
    "screenshot.png": "<sha256>"
  },
  "permissions": [{ "kind": "net", "hosts": ["api.github.com"] }]
}
```

`scripts/entry.py octo/ci-watch <commit> [path]` writes the entry for you. `path` is the plugin's folder
when the repository has more than one. Users get exactly these files: Wraithgrid checks the hashes at the
install and at every start.

## Before you open it

- The repository is public and has a licence, and the source of this build is in that commit.
- The commit is on the default branch, or has a tag.
- The README says how to build `plugin.wasm`.
- The description says what the plugin does, plainly. If it sends anything anywhere, it says what and
  where.
- It asks only for permissions it uses.
- `screenshot.png` is a real picture of it, 1.5 MB at most. It is optional.
- Name and icon don't pretend to be Wraithgrid, a CLI, or somebody else's product.

## The review

A check compares hashes, manifest and permissions, looks at what the module imports, and that the commit
belongs to your repository. Then a person reads the source.

- An owner of the plugin's repository opens the pull request or approves it.
- A plugin that can read chats or files **and** has a network needs a **second reviewer**.
- A new version with more permissions says why.

We can't prove yet that `plugin.wasm` was built from the source beside it. If your build is
reproducible, say how: it makes the review much faster.

## A bad plugin

Report it privately through this repository's **Security** tab. A build that must not run is added to
`blocked` with the hash of its module; Wraithgrid turns it off the next time it reads the catalog.
