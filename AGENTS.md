# Guidance for coding agents

[Dekopon's](https://github.com/dekopon-agents/dekopon/blob/main/AGENTS.md) boundaries, Rust guidelines and
rules for comments apply here.
[provider-workflows](https://github.com/dekopon-agents/provider-workflows#build-locally) builds the
component.

- Releases, grants, bindings, live calls and version bumps need the owner's yes.
- The two commands do nothing but succeed. The gateway starts and ends the follow, because only it hears the
  chat.
- Keep the capability IDs `dekopon-provider-follow.stay` and `dekopon-provider-follow.leave` because
  the gateway looks for them by name.
