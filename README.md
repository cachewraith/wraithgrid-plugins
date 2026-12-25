# Wraithgrid plugins

The catalog of plugins for [Wraithgrid](https://github.com/cachewraith/wraithgrid-app), the crate to
write one in Rust, and two samples.

A plugin is a WebAssembly file and a manifest. It adds commands to the palette and the `/` menu, a
side panel, settings and themes, and it hears when a turn ends or an approval is needed. It runs in a
sandbox: no files, network, processes or environment of its own. What it may do goes through
Wraithgrid, which checks at every request what the user agreed to.

> The interface is version **1.0** and a **preview**: it can still change until two plugins from other
> people use it.

Plugins are for Wraithgrid's own window. Mods for claude's screen are something else: Settings →
Claude mods.

## Install one

Settings → Plugins → Catalog → **Install**. The question before it says what the plugin may read or
reach, and in which projects.

## Write one

You need Rust and its `wasm32-unknown-unknown` target.

```sh
rustup target add wasm32-unknown-unknown
git clone https://github.com/cachewraith/wraithgrid-plugins
cp -r wraithgrid-plugins/samples/checklist wraithgrid-plugins/samples/my-plugin
```

Change the name in `Cargo.toml` and the `id` in `wraithgrid-plugin.json`, then:

```sh
cd wraithgrid-plugins
scripts/build.sh my-plugin
```

In Wraithgrid: Settings → Plugins → **Load from folder…** → `samples/my-plugin`. After a new build it
reloads by itself, or, when it asks for a permission, once you press **Reload**. **Show log** has its
log, its crashes and the requests that were refused.

```rust
use wraithgrid_plugin::{notify, plugin, Message, Plugin};

#[derive(Default)]
struct Hello;

impl Plugin for Hello {
    fn handle(&mut self, message: Message) {
        if let Message::Command { .. } = message {
            let _ = notify("Hello");
        }
    }
}

plugin!(Hello);
```

### The manifest: `wraithgrid-plugin.json`

| Field | |
|---|---|
| `id` | Lowercase letters, digits and `-`, 40 at most. It never changes. |
| `name`, `author`, `version` | Shown. The version is `1.2.3`. |
| `description` | One or two sentences, 300 characters at most. |
| `api` | `"1.0"` |
| `minAppVersion` | Optional, such as `"2.20.0"`. |
| `commands` | Up to 20: `id`, `title`, `description`. |
| `panel` | `title` and `icon`, for a side panel. |
| `settings` | Fields: `id`, `label`, `description`, `kind` (`switch`, `choice` with `options`, `text`, `number` with `min` and `max`, `secret`) and `default`. |
| `themes` | Wraithgrid theme files, as JSON objects. Text must be readable on every background. |
| `events` | `turn.finished`, `approval.needed`, `chat.opened`, `chat.closed`, `project.changed` |
| `permissions` | See below. |

### Permissions

| | Allows |
|---|---|
| `{ "kind": "chats.read" }` | Titles and messages of the chats in the projects the user chooses |
| `{ "kind": "files.read" }` | Files in the projects the user chooses, without `.git`, ignored files and files that hold secrets |
| `{ "kind": "net", "hosts": ["api.example.com"] }` | HTTPS to exactly those hosts, 10 at most |

Ask for as little as you can. A plugin that reads and has a network is announced as "can read chats and
send them to anyone". There is no permission to run a command, send a message, answer an approval, or
see an account.

### What it can ask for

`call("name", json!({ … }))`; the crate has functions for the common ones.

| Request | |
|---|---|
| `app.info`, `time.now`, `log { text }` | |
| `settings.get` | The values of the manifest's settings |
| `storage.get { key }`, `storage.set { key, value }`, `storage.keys` | 1 MB in all |
| `panel.set { body }` | The whole panel, 500 parts at most |
| `notify { text }` | 6 a minute; not in the user's quiet hours |
| `draft { text }` | Text by the open chat's message box. Only right after a click, never sent |
| `open_link { url }` | Only right after a click. The user sees the address first |
| `projects.list`, `chats.list`, `chats.read { chat, last }` | `chats.read` |
| `files.list { project, path }`, `files.read { project, path }` | `files.read` |
| `net.fetch { url, method, headers, body }` | `net` |

A refusal is `{ "error": { "code", "message" } }`; the codes are `denied`, `unsupported`, `invalid`,
`not_found`, `too_often`, `too_large` and `failed`.

### The panel's parts

`section { title }`, `row { id, label, detail, icon, state, actions }`, `text { text }`,
`button { id, label }`, `input { id, label, value, placeholder }`, `toggle { id, label, value }`,
`select { id, label, value, options }`, `progress { label, value }`, `divider`.

`state` is `ok`, `warn`, `error` or `busy`. An action is `{ id, label, icon }`, three to a row. Icons are
Wraithgrid's own: `Check`, `Trash`, `Pencil`, `Reply`, `Restart`, `Globe`, `File`, `Folder`, `Clock`, `Star`…
([all of them](https://github.com/cachewraith/wraithgrid-app/blob/main/scripts/gen-icons.py)). What the
user does with a part comes back as an `Action` with its `id`.

### Limits

2 seconds for one message and 5 seconds of work a minute, 64 MB of memory, 4 MB for the module. Waiting
for the network isn't work. After three crashes in five minutes a plugin is turned off.

### Another language

A module exports `wg_alloc(len) -> ptr` and `wg_handle(ptr, len) -> ptr << 32 | len`, and imports only
`wraithgrid_v1.call(ptr, len) -> ptr << 32 | len`. Everything is JSON in UTF-8. `sdk/src/lib.rs` is all
there is to it.

## List one

See [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

MIT. The plugins listed here have their own.
