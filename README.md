# dekopon-provider-follow

Let a Dekopon agent hear everyone's messages without a mention in a Discord
channel or Slack thread. The agent runs these commands in the conversation.

```console
follow stay   # Start or resume following here
follow leave  # Stop receiving unmentioned messages here
```

Both succeed silently. The gateway applies the change to this agent and
conversation only after the broker authorizes the command and the component
succeeds. The follow lapses after 24 hours without an agent reply. Each
agent reply renews it. To end it sooner, ask the agent to run `follow leave`
before replying, or send `stop` (a default gateway stop word).

## Check the published component

From this checkout with [Dekopon v0.224.0](https://github.com/dekopon-agents/dekopon/releases/tag/v0.224.0)
on your PATH, try Discord below or change the `chat` line to `chat=slack`. The downloads
fetch [Follow v0.3.0](https://github.com/dekopon-agents/dekopon-provider-follow/releases/tag/v0.3.0)
and core's [shared registration](https://github.com/dekopon-agents/dekopon/blob/v0.224.0/examples/slack/follow-broker.yaml).
The check runs offline with a synthetic principal. It starts no service and
needs no chat credentials.

```sh
(
  set -eu
  umask 077
  chat=discord
  demo=$(mktemp -d)
  mkdir "$demo/broker.d"
  release=https://github.com/dekopon-agents/dekopon-provider-follow/releases/download/v0.3.0
  core=https://raw.githubusercontent.com/dekopon-agents/dekopon/v0.224.0/examples/slack
  curl -fsSL "$release/follow-provider.wasm" -o "$demo/follow-provider.wasm"
  curl -fsSL "$release/follow-provider.wasm.sha256" -o "$demo/follow-provider.wasm.sha256"
  (cd "$demo" && shasum -a 256 -c follow-provider.wasm.sha256)
  curl -fsSL "$core/follow-broker.yaml" -o "$demo/broker.d/follow-broker.yaml"
  case "$chat" in
    discord) cp examples/follow.cedar "$demo/broker.d/follow.cedar" ;;
    slack) curl -fsSL "$core/follow.cedar" -o "$demo/broker.d/follow.cedar" ;;
    *) echo "Choose discord or slack" >&2; exit 1 ;;
  esac
  cat > "$demo/broker.d/broker.yaml" <<'YAML'
apiVersion: dekopon.dev/brokerd/v1alpha1
socketPath: ../broker.sock
providers: [../follow-provider.wasm]
identities: [{uid: 502, principal: dekopon-gatewayd}]
principals:
  alice: {subjects: ["drn:discord:user::42", "drn:slack:user:t01234567:u01234567"]}
YAML
  echo "$demo"
  dekopon-brokerd check --materialized "$demo/broker.d"
)
```

Expect `follow-provider.wasm: OK`, the temporary directory, policy and
identity digests, and a final `ok`. This checks loading. It makes no
authorization request.

## Choose a route and permit

Register the component and the shared capabilities once. Only the broker
grants access. Keep the separate `agent.prompt` grant and map the authenticated
sender to your principal. Both examples permit `stay` and `leave` for `alice`
using `assistant` via `dekopon-gatewayd`. Match these names, the transport
name and the conversation IDs to your configuration.

**Install only the selected Follow permit.** Remove any older, broader
permit for these actions. Cedar permits add together, so a narrower one
cannot restrict a broader one.

The gateway derives support from a journal (`sessions.memory.path`) and
either Slack Socket Mode or Discord with message content enabled. A
`channel` route also matches its threads. Cedar can distinguish them.

### Discord channel

Enable the **Message Content** intent for the bot in the Discord developer
portal. In core's [Discord gateway](https://github.com/dekopon-agents/dekopon/blob/v0.224.0/examples/standalone-gateways/discord.yaml),
adapt these sections, keeping the other session settings.

```yaml
transports:
  - name: discord
    kind: discordGateway
    botTokenEnv: DISCORD_BOT_TOKEN
    messageContent: true
routes:
  - transport: discord
    conversation: {kind: [channel], container: "100", ids: ["200"]}
    agent: assistant
    memory: {mode: persistent}
sessions:
  memory: {path: journal}
```

[examples/follow.cedar](examples/follow.cedar) permits both commands in
guild `100`, channel `200` only. Threads and other channels are excluded.

### Slack thread

Use core's [Slack Follow guide](https://github.com/dekopon-agents/dekopon/blob/main/examples/slack/follow.md)
and [app manifest](https://github.com/dekopon-agents/dekopon/blob/main/examples/slack/manifest.yaml)
for scopes and event subscriptions. Keep the journal in the
[Slack gateway](https://github.com/dekopon-agents/dekopon/blob/v0.224.0/examples/standalone-gateways/slack.yaml)
and replace its direct-message route with this one so a mention can open a thread.

```yaml
routes:
  - transport: slack
    conversation: {kind: [channel], container: t01234567, ids: [c01234567]}
    agent: assistant
    memory: {mode: persistent}
```

Use [core's Slack permit](https://github.com/dekopon-agents/dekopon/blob/v0.224.0/examples/slack/follow.cedar)
alone. The opening post has kind `channel`. The permit requires kind `thread`
and a thread ID under parent channel `c01234567` in workspace `t01234567`.
To allow just one thread, also require `context.conversation.thread` to equal
its root timestamp. In an allowed thread, answering a mention from someone
granted `stay` can start following automatically. Anyone there can send
`mute` to end it.

### Check the route and policy offline

Run `dekopon-gatewayd check gateway.yaml` with your agent catalog. With
gateway attestation, subject mappings and prompt policy in place, run
`dekopon-console access gateway.yaml broker.d`. Look for both Follow actions
on the Discord channel or Slack thread row only. Change the channel ID in
a copy of the route and check again. Neither action should appear.

## Component contract

`dekopon-provider-follow.stay` and `dekopon-provider-follow.leave` take
closed, empty objects (`{}`), with `LocalWrite` effects and `Low` risk. They
need no host effects (`Needs = ()`). The component imports only the SDK's
standard I/O interface and stores nothing. The gateway owns tickets,
debounce, lapse and self-leave. Follow grants no other capabilities and
does not enable recall or durable memory.

## Build and verify

Rust 1.98.1 and SDK/testkit =0.106.0 are pinned. With
[provider-workflows](https://github.com/dekopon-agents/provider-workflows) checked
out beside this repository, run the gates in [AGENTS.md](AGENTS.md).
`../provider-workflows/build.sh` produces `follow-provider.wasm` and its checksum.
The size options (fat LTO, `opt-level = "z"`, `panic = "abort"`, stripped
symbols) come from `[profile.release]` in `Cargo.toml`.

## Release

The `Release from main` workflow releases a commit on `main` as the next version; the
tag-triggered shared workflow publishes the component.

Licensed under MIT OR Apache-2.0.
