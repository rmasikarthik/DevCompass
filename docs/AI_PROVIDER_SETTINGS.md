# AI provider settings

## User experience

Learners select an AI provider independently of their programming language
and course:

- **Free / free-tier** — subject to changing quotas, eligibility, and terms.
- **Paid** — metered or subscription-backed services.
- **Local** — models running on the learner's machine.
- **Custom** — compatible endpoint configured by the learner.

Provider catalogs should show model capabilities, context limits, authentication
state, pricing/quota notes, terms/privacy links, and when this information was
last verified.

## Settings model

The initial settings type includes:

- active provider and model IDs
- ordered fallback provider IDs
- cloud-provider consent
- local-model preference

A later settings UI can support different model choices for teaching, debugging,
code review, and exercise generation.

## Credentials

Never store API keys in source code, SQLite, workspace settings, logs, or
telemetry. Store secrets in the operating system credential manager (macOS
Keychain, Windows Credential Manager, or Linux Secret Service). Persist only a
credential reference in application settings.

## Fallback and privacy

Fallback should be optional and transparent. Do not silently send local code to
a cloud provider. Before switching from local to cloud, explain the privacy
implications and potential cost and obtain consent. Treat rate limits, quota
exhaustion, authentication errors, outages, and malformed responses as
different failure classes.

## Pi integration

Pi is the first agent-runtime adapter, not the learning platform. Keep Pi
replaceable behind the provider/runtime boundary. Restrict its available tools:
the tutor needs approved lesson and editor context, not unrestricted shell or
filesystem access. Student program execution belongs in a separately
restricted runner.
