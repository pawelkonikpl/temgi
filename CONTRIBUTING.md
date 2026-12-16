# Contributing to Temgi

Thanks for wanting to help. Temgi is small on purpose, so a first contribution can be read,
understood and reviewed in one sitting. This page explains how work flows and what we expect from
code.

## Ways to help

- **Pick a good first issue or a roadmap item** from the [README](README.md#contributing).
- **Report a bug**: open an issue with the steps, what you expected and what happened.
- **Suggest a feature**: open an issue describing the problem first, not only the solution.
- **Improve docs or the UI**: small fixes can go straight to a pull request.

## Set up

`make setup && make dev` does all of this (run `make` to see every target). By hand:

```bash
docker compose up -d db
cp .env.example .env
(cd web && bun install && bun run build)   # the UI, built into web/dist (needs Bun 1.4+)
cargo run                    # http://localhost:3000, migrations run on start
./scripts/seed-demo.sh       # optional demo data (needs jq)
```

The UI in `web/` is React + TypeScript. Keep `bun run watch` running in `web/` while you work: it
rebuilds `web/dist` on every change, then reload the browser. Run `bun run typecheck && bun run lint`
before you push.

## How a change flows

Every feature goes through five steps. The plan file is the heart of it: it is what reviewers and
tests are measured against.

1. **Plan.** Write `.github/task/<slug>.md` with the goal, definitions of the terms the change
   relies on, and acceptance criteria as a table of concrete input → expected result, including
   negative examples and edge cases. Start with `Status: draft`. Look at the existing files in
   `.github/task/` for the shape. A maintainer approves it by setting `Status: approved`.
2. **Implement** what the approved plan says. If the plan turns out wrong, update the plan (back to
   `draft`) instead of improvising in code.
3. **Review.** Open a pull request; a maintainer reads the diff against the plan.
4. **Test.** Add automated tests for the plan's acceptance criteria, negative examples included.
5. **Verify.** Before merge, go through a short checklist of what could break, built from the plan
   and the diff.

Bug fixes and docs changes can skip the plan file; describe the problem in the pull request instead.

## Code rules

- **English everywhere** in the repository: code, comments, commit messages, plans and docs.
- **Small files.** Aim for at most about 300 lines per file (500 is the hard limit) and about 40
  lines per function. Split by responsibility, not by line count. Don't grow a file that is already
  over the limit; put new code in a new module.
- **Contracts between layers.** `domain` defines the traits (`src/domain/ports.rs`), `infra`
  implements them, `service` holds the use cases, `api` only adapts HTTP/MCP to services. Business
  logic never imports infrastructure, and there are no circular imports.
- **Features land in both doors.** If something is useful to a human in the UI, consider exposing it
  through MCP too; both call the same service.
- **Never weaken a check to make it pass**: don't delete or loosen tests, don't skip them, don't
  swallow errors.
- Run `cargo fmt`, `cargo clippy --all-targets` and `cargo test` before pushing (see
  [Tests](README.md#tests)); CI runs them and the Playwright suite in `e2e/` on every pull request.
- New API behaviour comes with an integration test in `tests/`, new UI behaviour with a Playwright
  test in `e2e/tests/`.

## Pull requests

- One topic per pull request, branched from `main`.
- Link the plan file (or the issue for a bug fix) in the description.
- Include a screenshot for UI changes.
- Keep the README's REST and MCP reference accurate when you change the API.
