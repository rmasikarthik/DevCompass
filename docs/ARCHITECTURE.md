# DevCompass architecture

## Product boundary

DevCompass owns the learning experience: curriculum, teaching strategy, learner
context, exercises, assessment, progress, privacy decisions, and IDE UX. Agent
runtimes and model providers are replaceable infrastructure behind interfaces.

## Layers

1. **IDE adapter** — VS Code extension initially. Captures approved editor
   context and displays course and teacher panels.
2. **Learning core** — language-neutral courses, lessons, objectives, mastery,
   and learner progression.
3. **AI teacher/orchestrator** — chooses explain, hint, review, debug, exercise,
   or assessment workflows and builds bounded prompts.
4. **AI provider/runtime adapters** — Pi RPC initially; direct provider and
   local model adapters can be added without changing learning logic.
5. **Language adapter core** — common validate, execute, test, format, and
   diagnostic contracts.
6. **Language plugins** — Rust first; Python, Java, Go, and others later.
7. **Storage/security** — progress persistence, OS credential references, and
   isolated execution services.

## Key invariants

- Switching models/providers must not reset courses or learner progress.
- Learning core must not import a specific language plugin or AI runtime.
- Language adapters expose capabilities; they must not define teaching policy.
- Provider category (free-tier, paid, local, custom) is user-visible metadata.
- Cross-category fallback must honor cloud consent and disclose possible cost.
- Model responses are untrusted input; validate structured output before use.
- Student code execution must not run inside the AI agent process.
- AI-generated edits and commands require user approval.

## First vertical slice

Deliver one complete Rust beginner lesson: load lesson -> explain -> present
exercise -> edit code -> validate/test with Rust tools -> explain diagnostics ->
record completion. Add another language only after this workflow works end to end.

## Initial workspace

- `ai-provider-core`: provider trait, typed task/request/response, settings,
  and in-process registry.
- `pi-rpc`: process wrapper for Pi's JSON-lines RPC interface.

Pi's current documented startup mode is `pi --mode rpc --no-session`; normal
CLI options such as `--provider` and `--model` can select the runtime. The
RPC client must correlate command responses by ID and continue consuming events
until `agent_settled` when it needs to know a run has finished. See
[Pi RPC documentation](https://docs.pi.dev/latest/rpc). The current crate is a
small transport scaffold, not a complete protocol client.
