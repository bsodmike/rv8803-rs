# AGENTS.md

Guidance for agents when working in this repo.

## Context

- `docs/prds` at the root of this project are the Product Requirements Documents (PRD) .
- _Grilling_ and/or _Planing_ (plan mode): at the end, record any appropriate changes in the PRD document, so that it is
  always a valid document. You may create ADRs (Architecture Decision Record) as appropriate in `docs/adrs`; all adrs
  should have the format `YYYY-MM-DD.adr-<DESC>.md`, where `<DESC>` is a short description that is (i) lowercase and (
  ii) separated by single dashes only.

## Writing code

- Do not use emojis anywhere in code or docs.

### Writing Rust code

- Limit comments to 1 to 2 lines, keep them short. If you comment does not provide any value beyond meaning provided by
  a function name for example, opt not to leave any comment at all. Document comments such as these with "///" that are
  verbose and effectively useless should not be added.
- If you are asked to contribute any code to this repo you need to start it with "// AGENT: one-line explanation goes
  here" for every function added. Replace AGENT with your name, i.e. Claude