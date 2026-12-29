# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.0] - 2026-12-29

- Document Follow setup for Discord channels and Slack threads (#19)

## [0.3.0] - 2026-12-28

- Report missing follow components at each test call site (#18)

## [0.2.0] - 2026-12-26

- feat: follow help says the agent already follows, and when to leave (#17)
- Release from main, without a pull request (#16)

## [0.1.5] - 2026-12-22

### Changed

- `follow --help` tells the agent to prefer following: on its first reply in a thread or group DM it runs `follow stay`, unless it was asked for a single answer. Elsewhere it follows only when asked.

## [0.1.4] - 2026-12-15

### Changed

- Release builds are size-optimized: the component is about a third smaller, with no behavior change.

## [0.1.3] - 2026-12-08

### Changed

- `follow --help` tells the agent to run `follow stay` on its first reply in a group DM thread, unless someone asks for a single answer.

## [0.1.2] - 2026-12-07

### Changed

- `follow --help` carries when to stay and leave, so a deployment no longer needs a gateway-wide prompt for it.

### Security

- Update `serde_json` to 1.0.157 to clear RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

## [0.1.1] - 2026-12-05

### Changed

- `follow --help` asks agents to put follow on the first line of a script they are already running.

### Security

- Update the locked test-harness Wasmtime to 50.0.4 and `url` to 2.5.9 to clear RustSec advisories, including those cleared by the earlier 49.0.6 update (RUSTSEC-2026-0422 through 0424 and 0566 through 0573).

## [0.1.0] - 2026-10-22

### Added

- `follow stay` and `follow leave` request broker-authorized conversation follow transitions with no arguments or output.
