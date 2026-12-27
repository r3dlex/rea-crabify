# Review identity: glenn-the-frog

The agents hold a second GitHub identity for review actions and merges, distinct from the agent identity that pushes and opens PRs. This page is the operational contract for `r3dlex/rea-crabify`. It condenses [r3dlex/superman's `docs/agents/review-identity.md`](https://github.com/r3dlex/superman/blob/main/docs/agents/review-identity.md), which holds the rationale, the dated decisions and the full command forms. Nothing here is softer: where this page is shorter, that page's rules hold as they are.

| Who | Login | May |
| --- | --- | --- |
| André, the human approver | `br4vesirrobin` | Approve, request changes, comment on and merge any PR himself |
| The review identity, an approver whose credentials the agents hold | `glenn-the-frog` | Review, approve and merge the PRs the agent identity authored, under the conditions below |
| The agent identity, a non-approver: GitHub App `r3dlex-superman-bot`, app id 5526100 | `r3dlex-superman-bot[bot]` | Author commits, push `spec/*`, `ticket/*` and `chore/*` branches, open and update PRs |

## Who may act, and how

- **As the agent identity** an agent takes every forge act that the next bullet does not give the review identity: push, open a PR, answer a review, fix. It never approves and never merges.
- **As the review identity** an agent approves, requests changes, comments on and merges PRs that the agent identity authored, once every condition in [An agent merge](#an-agent-merge) holds. Its exact-head `APPROVED` counts like any approver's; its `CHANGES_REQUESTED` blocks like any approver's.
- **André** may approve and merge any PR himself. His review counts whenever he gives it: his `CHANGES_REQUESTED` blocks an agent's merge until he changes it.
- **No agent, under either identity, dismisses a review.**
- **The rule covers only PRs the agent identity authored.** This page authorizes the review identity's acts on `r3dlex/rea-crabify` and on no other repository. A PR authored by `glenn-the-frog` itself cannot be agent-approved, because GitHub forbids self-approval; it waits for André.

## The fence

`glenn-the-frog` is an owner of the `r3dlex` organization, so it is `admin` on every repository of the organization. Only this fence holds that power back. As the review identity an agent **never**:

- resolves a review thread. A thread it opened is André's to resolve.
- updates a PR's branch. A fix is pushed as the agent identity.
- merges with `--admin`.
- creates, moves or deletes a tag.
- changes settings, rulesets or collaborators.
- reviews a PR authored by `glenn-the-frog`.
- runs with ambient personal `gh`. Every command goes through the wrapper below.

## Credentials

- The token is `GH_TOKEN_GLENN_THE_FROG` in the shell's exports. It is never in a file in the repository, never committed, and never exported as `GH_TOKEN` or `GITHUB_TOKEN` in an agent shell.
- Its `gh` config dir is `~/.config/superman-reviewer/gh`, separate from the agent identity's `~/.config/superman-agent/gh`.
- Use the wrapper `~/.config/superman-reviewer/review-gh`, always with both inherited tokens unset. Check the identity before its first use:

  ```bash
  env -u GH_TOKEN -u GITHUB_TOKEN ~/.config/superman-reviewer/review-gh api /user --jq .login   # glenn-the-frog
  ```

- Nothing is posted from André's account. The record of his answer is the agent identity's comment, made as `r3dlex-superman-bot[bot]`.

## An agent merge

An agent merges a PR as the review identity only when all six conditions hold on the PR's current head. When one fails, leave the PR unmerged.

1. **Author.** The agent identity authored the PR.
2. **Independent code review.** A code review ran on the pushed head, from the PR's base, in a context that did not author the change: a fresh session or subagent, never a fork of the authoring session, given the diff and the ticket, spec and ADRs it is judged by. It rates every finding and gives a verdict.
3. **Fix loops complete.** Every finding is addressed: fixed on a new head; withdrawn by the review that raised it or by a fresh review on the same head; or answered by the authoring session and accepted by a later fresh review. An answer alone closes nothing, and the authoring context never withdraws a finding.
4. **Checks.** Every required check is successful on that head against the current base. The ruleset `main-fully-green` requires `gates (macos-arm64)`, `gates (linux-x64)`, `gates (linux-arm64)`, `archgate` and `checks`.
5. **Approval, then merge.** The review identity's latest review is `APPROVED` on that head, and no approver's latest review is `CHANGES_REQUESTED`. The approval body names the head, the review verdicts given on it, and how each finding was closed. The merge goes through the wrapper, never with `--admin`.
6. **André's acts.** A PR that changes who approves or merges, or that removes or weakens a required check or gate, is merged only by André, never by an agent. This includes changes to this page, the merge rules in `AGENTS.md`, `CONTRIBUTING.md`, `docs/spec/flow.md` and `docs/spec/spec.md`, and the `identity` block of `superman.config.json`.

## When a condition fails

Leave the PR unmerged. A finding raised later, or a head that moved (a fix, or a rebase onto a moved base), returns the PR to the code review of condition 2: the agent identity pushes the fix, and the review runs on the new head before a new approval. A condition that no fix meets goes to André, with the failing condition named.
