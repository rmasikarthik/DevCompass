# DevCompass

> **Your AI-Powered Guide to Learning and Mastering Code.**

DevCompass is an AI-powered programming learning platform designed to act as a personal trainer for developers. It helps learners understand concepts, practice with real code, interpret errors, and build lasting programming skills through step-by-step, AI-guided learning.

## What we're building

- **An AI teacher, not just a code generator:** explanations, questions, progressive hints, code reviews, and debugging guidance.
- **A multi-language learning platform:** Rust is the first supported language; Python, Java, Go, and others can follow.
- **Provider choice:** learners can choose free-tier, paid, local, or custom AI providers without losing course progress.
- **IDE-native learning:** a VS Code experience with a code editor, course explorer, and AI teacher panel.
- **Learner-controlled progress:** lessons, exercises, assessments, and learning history persist independently of the selected AI provider.

## Initial technology direction

| Area | Initial choice |
|---|---|
| Core learning engine | Rust |
| IDE integration | VS Code extension (TypeScript) |
| First language adapter | Rust |
| First agent runtime | Pi (RPC integration) |
| AI architecture | Provider-independent interface |
| Initial persistence | SQLite |
| Execution | Separate restricted code runner |

Pi is an optional agent runtime behind an abstraction. The learning engine, curriculum, progress model, and language adapters remain independent of Pi and any specific model vendor.

## Project status

**Early architecture / foundation stage.** Interfaces and scaffolding are being established before the end-to-end Rust learning workflow is implemented. Provider catalog discovery, secure credential storage, sandboxed execution, and the VS Code UI are planned work—not completed features yet.

## Repository layout

- `crates/ai-provider-core` — provider contracts, registry, and user settings.
- `crates/pi-rpc` — initial Pi JSON-lines RPC process adapter.
- `docs/` — architecture, provider settings, and roadmap.
- Future modules: generic learning core, language adapter core, Rust adapter, exercise engine, progress engine, storage, security, and VS Code extension.

## Getting started

Prerequisites: Rust stable toolchain and Cargo.

```bash
cargo check --workspace
cargo test --workspace
```

To exercise the Pi integration, install and configure Pi separately, ensure the `pi` executable is on your PATH, and consult [Pi documentation](https://pi.dev/). The RPC scaffold is intentionally minimal and should be validated against the installed Pi version before relying on it.

## Safety and privacy principles

- Never store API keys in source files, SQLite, or workspace settings; use the operating system credential store.
- Do not silently route private code from a local model to a cloud provider.
- Explain provider changes and possible costs before fallback across provider categories.
- Keep arbitrary student-code execution outside the AI agent process, with resource limits and isolation.
- Require learner approval before applying AI-generated edits or running suggested commands.

## Contributing

The architecture is intended to make additional languages and providers additive contributions. See [Architecture](docs/ARCHITECTURE.md), [AI provider settings](docs/AI_PROVIDER_SETTINGS.md), and [Roadmap](docs/ROADMAP.md).

## License

No license has been declared yet. All rights are reserved by the project owner unless and until a license is added.
