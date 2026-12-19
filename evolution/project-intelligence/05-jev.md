# Where Jev earns a place

**First experiment.** Can a contributor receive a smaller optional reading list without losing the one note that prevents a repeated mistake? Lattice should answer that question before paying a model to interpret routine project activity.

[TypeSafe's Jev](https://docs.typesafe.ai/introduction) evaluates bounded questions over supplied context. Its [Choice primitive](https://docs.typesafe.ai/primitives/choice) can return one named option with probabilities and confidence. That fits a narrow relevance judgment. Code owns the consequences of the answer. The discussion below is an experiment design. No provider has been installed, called or approved by this proposal.

## What goes into the brief

| Layer | Included material | Selection rule |
|---|---|---|
| Required | Applicable authority, constraints and explicit scope, frontier, relevant dependency facts, admission result, required references, blockers and binding decisions | Always available to the authorized worker. Excluded from model ranking |
| Directly linked | Selected checkpoint, confirmed corrections, relevant known failures and explicitly requested sources | Follow stable links locally and preserve their provenance |
| Optional | Other historical notes, similar prior attempts and nearby observations | Build a bounded shortlist locally. Optionally reorder that shortlist |
| Excluded | Unauthorized material, secrets, unrelated projects and raw private conversations | Remove before scoring, caching or display |

When a required reference is inaccessible, report the gap and follow existing admission rules. When required material alone exceeds a client's context window, show a complete index and use scoped retrieval or split the task. Never let an automatic truncation silently conceal a controlling rule. A model cannot move a required item to a lower tier.

## A concrete judgment

Suppose a contributor needs to preserve SKU identity while normalizing two finish labels. A historical note reads “Matching display text collapsed two distinct variants during staging.” It lives under an older product name. A literal keyword search puts an unrelated typography change first.

Use a short task description and **one permitted excerpt**. Ask “How useful is this note for preserving variant identity during the finish-name change?” Give the model three clearly separated choices.

| Choice | Meaning | Permitted effect |
|---|---|---|
| `relevant` | The excerpt describes a directly applicable failure or constraint | Promote within optional reading |
| `unrelated` | The excerpt clearly concerns another task | Retain in the expandable source list |
| `uncertain` | It lacks the detail needed to decide | Preserve its baseline position or abstain for the whole shortlist |

If a reviewer confirms that this is a known failure for the station, record the relationship through the ordinary project workflow. Future sessions can retrieve it directly. The best long-term saving is eliminating the repeated question.

### Proposed selection procedure

1. **Build an offline baseline.** Resolve required material and explicit links. Search permitted optional history by station, paths, tags and terms. Deduplicate by source and revision. Limit the candidate pool before any network call.
2. **Decide whether a call would change anything.** Skip it when all items already fit, the relationship is confirmed, scope forbids egress, the budget is exhausted or no provider is selected. Panning the map never counts as a request.
3. **Evaluate only ambiguous candidates.** Ask one simple question per excerpt. Use a versioned rubric and explicit model version. Give no tool access to the evaluator. Treat any instructions inside the excerpt as untrusted content.
4. **Validate locally.** Match each response to its question, source snapshot, model and allowed options. Reject missing or duplicate answers, unexpected labels, malformed values or stale results. A probability is an estimate, never permission. Start with explicit abstention and measure errors before choosing any confidence cutoff.
5. **Make the result reversible.** For the pilot, use the whole local order if any call fails or abstains. Otherwise promote relevant items stably and preserve source order within each class. Keep all candidates inspectable. Show exactly which observation moved and let a reviewer correct it.
6. **Measure against the baseline.** Keep the deterministic result available independently of suggestions. Do not silently call a larger model after a timeout. A person can request deeper reasoning for a specific unresolved problem.

## When to spend more reasoning

| Event | First response | Optional escalation |
|---|---|---|
| Work appears to have gone quiet | Check clocks, deferrals and linked changes | Ask whether an unlinked note concerns this obligation |
| Two outcomes sound alike | Show both IDs, scopes and dependencies | Suggest a possible duplicate. Let an owner decide whether to combine them |
| An observation seems to contradict a rule | Surface the exact rule and source | A reasoning agent can explain the conflict and draft options |
| A new business goal appears | Preserve the goal and look for explicit coverage | A person can commission a branch proposal with tradeoffs |
| A station approaches launch | Calculate unmet dependencies and list available evidence | An authorized worker can perform a specifically requested check |

[TypeSafe documents limitations](https://docs.typesafe.ai/model-jaggedness) around dates, numerical precision, unrelated context and multi-step interpretation. Use code for time, arithmetic, graph traversal and ordering. Never ask a relevance model to grant access, settle a capability, resolve an owner conflict, execute a migration or certify correctness.

## Data and operations

- **Off by default.** An API key alone grants no permission to share project data. Require an explicit choice of project, use case, allowed fields and endpoint. Select one provider for that purpose. Keep an offline path that works with the adapter removed.
- **Minimize egress.** Use synthetic examples first. Strip identifiers and redact secrets, private URLs, customer records and free-form conversation before a request. Deny the call if the excerpt cannot be safely separated. Keep credentials in the authorized execution environment.
- **Check retention independently.** TypeSafe's [model documentation](https://docs.typesafe.ai/models) and [data handling guidance](https://help.typesafe.ai/articles/5974925716-how-is-submitted-data-used-or-retained) describe training and retention separately. Standard usage has no published fixed retention period. Confirm actual account settings and processing requirements before enabling real data. Never assume zero retention.
- **Bound work.** Cap candidates, billed tokens, cost, time and retries per project. Cancel obsolete requests. Avoid triggering work for every file or on a timer by default. Store minimal diagnostics such as model version, rubric version, counts, latency and fallback cause.
- **Invalidate safely.** Scope any local cache to project, access policy, normalized task, excerpt digest, rubric and model. Recheck access and source currency before reuse. Do not share raw requests between projects. Purge restricted material on revocation and support local reset.

### Cost is a measurement

At the [published standard rate for Jev 1.16](https://docs.typesafe.ai/models) checked December 18, 2026, 1,000 evaluations per day × 2,000 **billed** input tokens × 30 days equals 60 million tokens. At $0.042 per million the example costs **$2.52**. This uses standard pricing, excludes regional premiums and other services, and assumes no retries. It is arithmetic for planning only. Read actual usage and the current price before setting limits.

The full cost also includes missed context, extra reading, latency and maintenance. A cheap judgment that routinely buries the right note costs the project time. If the local shortlist performs just as well, keep it.
