# Foundation refactor

Baseline ec1a562. Tested source 57ee94d. Version metadata remains 1.0.1. This branch prepares the next release.

## Review and decisions

| Priority | Finding | Response |
| --- | --- | --- |
| Critical | No critical defect reproduced during this phase. | Keep the provider protocols and existing ConPTY job mechanism. |
| High | Workers retained raw window handles after destruction. | Serialize asynchronous posting and invalidation. Stop polling on teardown. Release owned windows and GDI resources on failure paths. |
| High | History persistence and export kept data locks during disk access. | Copy under a short guard and persist outside it. Coalesce concurrent edits, including clear during save. |
| High | Nested dispatch could silently lose commands. | Defer scalar input and worker events while state is borrowed. Drop UI borrows before drawing. Keep destruction synchronous. |
| Medium | The entry point mixed Windows callbacks, transport, settings, tests and animation. | Split the host by responsibility, move testable policy into runtime and keep snapshots in qa_render_tests. |
| Medium | Quota classification depended on theme code. | Place selection and levels beside provider data. Use the same five-hour and weekly selectors in each view. |
| Medium | Settings saves and update checks lacked consistent failure paths. | Propagate storage results, use fixed diagnostics and restore a failed update state when a worker cannot start. |
| Low | Dead strings, a redundant style cycling path and unused Windows features added maintenance cost. | Remove them and the crate-wide dead-code allowance. Keep local drawing signature exceptions with reasons. |

The unversioned schema remains readable. A valid backup recovered without a primary now skips first-run onboarding, consistent with an existing installation. No live user files were migrated.

## Scope and residual debt

The largest pre-format function was the 515-line action dispatcher. It now spans 337 lines. After formatting, the longest function is the 772-line settings painter. It remains isolated in its view module. There is no new all-purpose controller. Configuration still names visual presets, and platform helpers remain near some adapters.

The source contains 29 explicit unsafe blocks versus 25 before. The increase includes narrower teardown and message operations. Window procedures are also unsafe functions. There are no static mut declarations. Two thread-local cells hold application state and live window identities. Popup menus are destroyed after tracking. GDI restores borrowed objects before releasing owned resources.

Text counts include test assertions. unwrap calls changed from 58 to 68, expect from 16 to 12, ignored bindings from 91 to 81 and unwrap_or_default from 12 to 6. Chart endpoint unwraps follow a minimum-two-samples branch. Some shell and cleanup calls remain best effort. See [architecture](../../docs/ARCHITECTURE.md) and [known issues](../../docs/KNOWN_ISSUES.md).
