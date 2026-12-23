# SigmaOS-warp

Warp terminal profile config manager in Rust for SigmaOS.

## Testing

```bash
cargo test
```

## Usage

```bash
sigmaos-warp --help    # list / launch / status — candidates: warp
```

## Commands

`list / launch / status — candidates: warp`

## License

GPL-3.0-or-later

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **tools** repositories:

- [SigmaOS-blender](https://github.com/AaryanSinghChauhan09/SigmaOS-blender) — Blender project/file manager, reads .blend file metadata (magic bytes, version) — SigmaOS integration for 3D creation suite: package management, config deployment, and CLI helpers.
- [SigmaOS-cline](https://github.com/AaryanSinghChauhan09/SigmaOS-cline) — AI-powered code editor integration for SigmaOS
- [SigmaOS-codexcli](https://github.com/AaryanSinghChauhan09/SigmaOS-codexcli) — OpenAI Codex CLI integration for SigmaOS
- [SigmaOS-crewai](https://github.com/AaryanSinghChauhan09/SigmaOS-crewai) — CrewAI multi-agent orchestration for SigmaOS
- [SigmaOS-cryptomator](https://github.com/AaryanSinghChauhan09/SigmaOS-cryptomator) — Cryptomator vault management for SigmaOS
