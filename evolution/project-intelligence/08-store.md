# Empress Signs rehearsal

The following store, records, answers and events are a planning exercise. The names of the systems give the example context. No customer records, real credentials, private design links or live store status are used.

**Release question.** Can a customer select a sign, see the right price, pay, receive a credible shipping promise and place an order the shop can fulfill? The first release is the store. Etsy and Google Shopping remain visible as later work.

## Read the two networks separately

In the architecture view the legacy WordPress and WooCommerce store supplies a catalog export. A migration tool prepares test records for Medusa, which uses its database and serves the admin and storefront. A scoped operator might inspect permitted reports. Marketplace feeds can consume approved product data later.

In the delivery view, an arrow means the next outcome requires the preceding one. The following diagram shows the ten outcomes used in the sample. Station colors would come from current state at render time.

```mermaid
flowchart TD
    A["1 · Catalog audit"] --> C["3 · Catalog acceptance"]
    B["2 · Medusa ready"] --> C
    B --> P["5 · Payment processing"]
    C --> D["4 · Product page"]
    C --> E["9 · Etsy listings"]
    C --> G["10 · Shopping feed"]
    D --> T["7 · Test order"]
    P --> T
    S["6 · Shipping rates"] --> T
    T --> L["8 · Store launch"]
```

At the start, CAP-1 and CAP-2 are settled, CAP-3 is active and the remaining seven outcomes are uncommitted. Shipping and payments have their prerequisites. Neither can become a second active capability. Product page depends on the approved catalog. A person can inspect it now. An independent design experiment using dummy data would need separate scope.

## Visit one · Choose an import strategy

The owner opens CAP-3. Both options use a test environment. Both leave a full reconciliation outstanding.

| Alternative | What it reveals first | What it risks missing |
|---|---|---|
| **Pilot ten representative signs** | Errors in common variations, identity, material names and price handling | Rare combinations outside the sample |
| Full test catalog | Unexpected exceptions, missing entries and volume issues | A large error list can obscure the first mapping defect |

Recommend the pilot while the mapping is uncertain. Include different materials, sizes, personalization and price bands. A preview adds a sample review to the current work. It does not add both alternatives as mandatory prerequisites. Cancellation restores the previous view without a write.

The owner chooses the pilot for the test store only. Eight listings match. Two contain “aged brass.” A proposed merge would collapse distinct variants. Record that failed approach, the unresolved display name and the invariant that both SKUs must survive. The fraction 8/10 describes the sample. It says nothing about overall launch progress.

## Visit two · Follow another route

The developer wants to configure shipping. The proposed **Park work** action shows an important warning. The sample database is on the original workstation. A reviewed summary can travel, but the test data has no portable reference yet.

Once context is preserved and the release is authorized, CAP-3 returns to uncommitted with a visible pause marker. The project is briefly idle. The developer activates CAP-6, finishes the rates and reconciles it. CAP-7 remains blocked by CAP-4 and CAP-5.

## Visit three · Come back after a week

The owner recorded “Display both as antique brass and retain both SKU identities.” The catalog mapping changed in the meantime. On another laptop the view can show the answer and the missing pilot data. It can also explain why the old merge is still unsafe.

| Source | Contribution to the return screen |
|---|---|
| Graph | CAP-3 and CAP-5 are dependency-ready. CAP-3 alone would unblock CAP-4 for launch |
| Checkpoint | Two specific variants still need comparison. The original test store is local |
| Owner decision | Both can share a display name. Their identities must remain separate |
| Repository comparison | The mapping changed after the saved observation |
| Optional judgment | An old staging note about collapsed variants might be useful to read |
| Optional reasoning agent | If requested, draft an explanation of the mapping difference for review |

Locate the original work or recreate the pilot with authorized inputs. Activate a fresh CAP-3 frontier under current constraints. Compare both variants, finish the wider reconciliation and settle only when the project makes that transition. The owner response alone never completes the catalog.

## Trace the state changes

Each row is the result **after** the named operation. Ready means uncommitted with settled prerequisites, including routes outside launch. An active capability still occupies the only frontier.

| Step | Active | Dependency-ready IDs | Open catalog return |
|---|---|---|---|
| R0 · Pilot interrupted | 3 | 5, 6 | No |
| R1 · Catalog parked | — | 3, 5, 6 | Yes |
| R2 · Shipping activated | 6 | 3, 5 | Yes |
| R3 · Shipping settled | — | 3, 5 | Yes |
| R4 · Owner answer received | — | 3, 5 | Yes |
| R5 · Catalog resumed | 3 | 5 | No |
| R6 · Catalog settled | — | 4, 5, 9, 10 | No |
| R7 · Product page activated | 4 | 5, 9, 10 | No |
| R8 · Product page settled | — | 5, 9, 10 | No |
| R9 · Payments activated | 5 | 9, 10 | No |
| R10 · Payments settled | — | 7, 9, 10 | No |
| R11 · Test order activated | 7 | 9, 10 | No |
| R12 · Test order settled | — | 8, 9, 10 | No |

CAP-8 is now eligible by dependency. The store has not launched. The table deliberately ends before any production action. The examples use short revision labels for the rehearsal only.

## Two surprises to rehearse

**A new route appears.** The owner wants loyalty rewards. Preview eligibility, balance display and redemption, then ask how refunds affect points. Keep the preview outside the confirmed launch scope. The nearby order route can widen without moving the selected catalog station. If the owner cancels, both the graph and its saved positions remain unchanged.

**A price check later fails.** Attach the result to its exact revision, variant and environment. Keep the previous successful observation. Highlight the affected order and launch path. A responsible person can propose remediation or reconsider dependencies. Avoid silently reopening a settled parent while leaving settled descendants in an invalid state.

## Transfer the idea

For an audio editor, the forgotten obligation might be a routing failure that appears only on one fixture. For a cross-platform filesystem standard, it might be a Linux behavior overlooked during Mac testing. For Lattice itself, start with the two-capability template. Each project supplies its own outcomes. The state meanings, return process and distinction between observed evidence and completed work remain the same.
