# vpanel

Async Rust SDK for the vPanel v1 API. Use an API key for automation or a sign-in session for interactive account and administration features.

## Try it

`cargo run --example test` checks health, readiness, public config and public locations. It defaults to `https://vpanel-api.vertexapp.net` and sends no credentials. Set `API_URL` to select a different API root, without `/v1`.

The authenticated examples read environment variables at runtime. In zsh, enter the key at the hidden prompt to keep it out of shell history.

```zsh
export API_URL=https://vpanel-api.vertexapp.net
read -rs 'API_KEY?vPanel API key: '
echo
export API_KEY
cargo run --example instances
```

Use an instance ID from `instances` or a location ID from `vnodes` in place of the sample IDs below. Each example needs permission for the routes it calls. Use a personal key for `favorites`.

| Run from the repo root | What it does |
| --- | --- |
| `cargo run --example instances` | Lists the admin inventory across all pages. |
| `INSTANCE_ID=123 cargo run --example instance` | Shows live status, CPU, memory and disk usage. |
| `cargo run --example favorites` | Lists your favorite instances and their workspaces. |
| `INSTANCE_ID=123 cargo run --example files -- /` | Lists files and sizes. Set `APPLICATION_ID` to browse an application's working directory. |
| `INSTANCE_ID=123 cargo run --example menus` | Reads menu definitions. Set `APPLICATION_ID` for an application menu. |
| `cargo run --example vnodes` | Lists nodes, locations and placement scores. Set `LOCATION_ID` to filter by location. |
| `LOCATION_ID=456 cargo run --example placement` | Previews which node would host a small Debian container without creating it or reserving capacity. |
| `cargo run --example blueprints -- paper` | Searches the blueprint library. Omit `-- paper` to list everything. |
| `cargo run --example inspect_blueprint -- ./package.vbp` | Uploads the archive to the configured API for inspection and prints its variables and menus. The panel doesn't save the package or run its scripts. |

All examples are read-only. The placement and inspection examples use POST for previews. The others use GET.

Run `unset API_KEY` when you're done. Git ignores local `.env` files. The SDK leaves environment loading to the caller.

## Use the client

```rust
use vpanel::{VPanel, Version};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("API_URL")?;
    let key = std::env::var("API_KEY")?;
    let panel = VPanel::new(&url, &key, Version::V1);
    let page = panel.instances().list().await?.data;

    for instance in page.instances {
        println!("{}  {}", instance.id, instance.name);
    }
    Ok(())
}
```

Keep the client around to reuse connections. The SDK sends bearer tokens only on authenticated routes and disables automatic redirects. Use HTTPS for remote APIs.

For a sign-in session, start with `VPanel::public(&url, Version::V1)`. Pass an `auth::Login` to `panel.auth().login(&input).await?`, then call `panel.with_token(&response.data.token)` to get a separate authenticated client. End that session with `client.auth().logout().await?`. Keep login responses and newly issued API keys private.

| Client entry point | What it covers |
| --- | --- |
| `health()`, `ready()`, `config()` | Availability, appearance, presets, frontend URL, SMTP and Resend |
| `auth()`, `account()` | Sign-in, registration, verification, recovery, profile and sessions |
| `panel_keys()`, `personal_keys()` | List, issue and revoke keys with a sign-in session |
| `access()`, `users()` | Permissions, roles, audit log, help and user administration |
| `workspaces()` | Members, invitations and permission overrides |
| `locations()`, `vnodes()` | Location directory, registration, monitoring, networks, pools and allocations |
| `instances()` | Admin inventory, placement, provisioning, assignment and lifecycle |
| `my_instances()` | Personal and workspace operations allowed by the panel |
| `instances().menus(id)`, `my_instances().menus(id)` | Menus, items, imports, scripts, readings and execution |
| `blueprints()`, `themes()` | Package libraries, editors, previews, assets and downloads |

Run `cargo doc --no-deps --open` for method signatures and request fields. Methods document the corresponding HTTP verb and path. `[/me]` indicates that the selected client scope determines the prefix.

## API details

- Panel keys use the admin inventory. Personal keys can use `my_instances()`. vPanel checks each action against the credential and permissions. Some routes, including key management and workspace membership, require a sign-in session.
- JSON methods return `ApiResponse<T>` with `data`, `status` and `code`. HTTP 202 means an operation was accepted. Query provisioning, backup or instance state to follow it. Avoid blindly replaying failed writes.
- IDs and permission bitfields are decimal strings. Pass `next_cursor` back as `before` on the next page. A nullable patch field uses `None` to leave it alone, `Some(None)` to clear it and `Some(Some(value))` to set it.
- For placement, set `location_id` and call `preview_placement`. Review the proposal and call `input.confirm_placement(proposal)` before `create` to pin the node and allocations. For `create_on`, supply the node ID as the method argument and omit the placement IDs in the body.
- For a .vbp install, use `blueprints::Install` with `Source::Upload` or `Source::Stored`. Use the reviewed SHA-256 for stored packages. Leave `Create.provisioning` empty. Pass a reviewed menu replacement only when you intend to replace existing menus.
- Open a package with `open` or `editor`, edit the document, then call `document.into_files()?` and pass those files to `build`. Replacing a stored package requires its original checksum.
- Menu values and actions can run guest scripts. To execute an item, pass its latest `updated_at`, an optional JSON value and the user's confirmation in `menus::Execute`.
- Downloads and package builds return a checked `reqwest::Response`. Use `.chunk().await?` for large transfers. File operations can return newline-delimited JSON. Read the final frame to check completion, even after HTTP 200.
- Terminal, logs and application consoles return a live `Socket`. Use `futures_util::StreamExt` and `SinkExt` with `vpanel::Message`. Terminals take binary input and JSON resize messages. Application consoles accept text frames like `{"type":"input","data":"status"}`.

