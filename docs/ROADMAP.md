# Development roadmap

## Milestone 1 — Foundation
- [x] Establish Rust workspace.
- [x] Define provider-independent request/response contracts.
- [x] Add provider settings and registry.
- [x] Add initial Pi RPC process scaffold.
- [ ] Verify RPC lifecycle and command/event handling against Pi.
- [x] Add fake-provider registry tests.
- [ ] Add CI and OS keychain integration.

## Milestone 2 — Generic learning model
- [ ] Define language-neutral course, module, lesson, objective, and exercise types.
- [ ] Define progress and mastery model.
- [ ] Define structured teacher response schema.

## Milestone 3 — Rust learning slice
- [ ] Add language adapter contract and registry.
- [ ] Implement Rust adapter using Cargo and rust-analyzer.
- [ ] Add beginner curriculum based on official Rust learning resources.
- [ ] Implement explain, hint, debug, review, and exercise workflows.

## Milestone 4 — VS Code experience
- [ ] Course explorer and lesson view.
- [ ] AI teacher panel beside the editor.
- [ ] Selected-code and active-file context capture.
- [ ] Provider/model settings UI.
- [ ] Explicit approval for edits and commands.

## Milestone 5 — Safety and personalization
- [ ] Sandboxed code execution with time, memory, and filesystem limits.
- [ ] SQLite progress/history storage.
- [ ] Provider usage and quota visibility.
- [ ] Consent-aware provider fallback.
- [ ] Adaptive exercises and mastery recommendations.

## Milestone 6 — Additional languages
- [ ] Python adapter and curriculum.
- [ ] Java adapter and curriculum.
- [ ] Go adapter and curriculum.
- [ ] Validate that new languages require adapters/content, not learning-core rewrites.
