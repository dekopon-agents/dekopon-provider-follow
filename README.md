# Follow for Dekopon

Follow lets a [Dekopon](https://github.com/dekopon-agents/dekopon) agent hear a whole Discord channel or Slack
thread without being mentioned each time. The agent runs `follow stay` to start or resume and
`follow leave` before its last reply. A follow ends after a day without an answer from the agent.
Anybody there can end it with `stop` by default, or with `mute` on Slack.

## Install

1. Add `ghcr.io/dekopon-agents/provider-follow` [by digest](https://dekopon-agents.github.io/providers/ship/#install)
   to `providers.yaml` alongside every provider you want to keep, then run

   ```sh
   dekopon-brokerd provider sync --provider-set providers.yaml --lock-file providers.lock.yaml --store store
   ```

   In `broker.d/broker.yaml`, replace `providers` with
   `providerSet: {lockPath: ../providers.lock.yaml, storePath: ../store}`. The broker refuses both together.
   Add [the Follow capabilities](https://github.com/dekopon-agents/dekopon/blob/main/examples/slack/follow-broker.yaml)
   once. This grants no access.
2. Set up the chat.

   **Discord.** In Discord's developer portal, turn on the bot's **Message Content** intent. In your
   gateway configuration, adapt these sections to your server, channel and agent.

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
     assets: {path: chat-files}
   ```

   **Slack.** Use Socket Mode, with the scopes and events in this
   [app manifest](https://github.com/dekopon-agents/dekopon/blob/main/examples/slack/manifest.yaml).
   Use the same `sessions` settings and a `channel` route with your Slack transport name.
   Write the workspace and channel IDs in lowercase in both the route and the Cedar permit.
   A channel route matches both the opening post and its threads.
3. Map the sender under `principals` and keep the separate `agent.prompt` permit. Adapt one Follow permit
   to your principal, agent, transport and IDs. Use [`examples/follow.cedar`](examples/follow.cedar) for
   a Discord channel or [the Slack permit](https://github.com/dekopon-agents/dekopon/blob/main/examples/slack/follow.cedar)
   for Slack threads.
   **Take out any older, broader permit for these two actions.** Permits add up, so the narrow one can't
   hold back the broad one.
4. With your agent catalog and gateway attestation in place, check your files offline.

   ```sh
   dekopon-gatewayd check gateway.yaml
   dekopon-console access gateway.yaml broker.d
   ```

   Both actions should appear only for the Discord channel or only for threads in the Slack channel.
   Change the channel ID in a copy of the route and check again. Neither action should appear there.
5. Mention the agent in the channel and ask it to follow. On Slack, continue in the thread.

## What it leaves open

- While it follows, the agent and its model's vendor get everybody's messages there.
- The Slack permit covers every thread of the channel. For one thread, also require
  `context.conversation.thread` to equal its root timestamp.
- On Slack, the agent can start following a thread just by answering someone allowed to use `stay`.

## Licence

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), as you choose.

Report a security hole
[privately, in the main repository](https://github.com/dekopon-agents/dekopon/security/advisories/new).
