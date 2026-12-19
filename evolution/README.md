# Lattice · Project intelligence and the living roadmap

**Evolution proposal · December 18, 2026**  
**Starting point** · [Lattice at 4369aad](https://github.com/NESDUB/lattice/tree/4369aad3ae3e7dccd518b374713d242ecdf106da)  
**Scope** · Design and evaluation only. The examples are synthetic. No runtime behavior changes.

**Make it safe to follow a new idea without losing the old one.** Let the repository remember the work. Let ordinary code keep the roadmap current. Bring in a model only for a specific judgment or a requested task.

| Responsibility | Default | What happens with AI disabled |
|---|---|---|
| Maintain state and compute consequences | Lattice rules, Git, graph traversal and local time calculations | The same states, blockers, eligible work and return points remain available |
| Understand ambiguous language | Optional ranking of permitted historical excerpts, starting with a Jev experiment | Direct links and local search provide the brief |
| Explore a complex tradeoff or implement a change | Explicitly scoped work by a contributor or reasoning agent | A person can use the same decision view and project rules |

The proposed experience is one continuously navigable network. Figma supplies the design vocabulary and can present controls. Every color carries a consistent meaning. A station can show what changed, ask for a decision or help someone return to work. Project authority stays in Lattice.

## Reading paths

[Read the complete guide](Lattice-Project-Intelligence.md) · [Download the documentation bundle](Lattice-Project-Intelligence-Docs.zip) · [Inspect the examples](project-intelligence/examples/)

For a quick tour, start with the [return visit](project-intelligence/01-product.md), then follow the [store rehearsal](project-intelligence/08-store.md). To evaluate the proposed AI boundary, read [the existing core](project-intelligence/02-core.md), [the Jev experiment](project-intelligence/05-jev.md) and [the comparison plan](project-intelligence/09-evaluation.md).

| Chapter | Question |
|---|---|
| [01 · Product](project-intelligence/01-product.md) | What should a person know within a minute of returning? |
| [02 · Core](project-intelligence/02-core.md) | Which answers does the existing repository already provide? |
| [03 · Continuity](project-intelligence/03-return.md) | What must survive a switch between unfinished tasks? |
| [04 · Attention](project-intelligence/04-attention.md) | Which quiet route deserves attention and why? |
| [05 · Jev](project-intelligence/05-jev.md) | Would optional semantic ranking save a contributor time? |
| [06 · Map](project-intelligence/06-map.md) | How should the canvas adapt while preserving location and meaning? |
| [07 · Actions](project-intelligence/07-actions.md) | How can a button lead to a real, authorized action? |
| [08 · Empress Signs](project-intelligence/08-store.md) | What happens across an interruption, an owner answer and a return? |
| [09 · Evaluation](project-intelligence/09-evaluation.md) | How could we demonstrate a benefit or decide to leave a feature off? |

## Example data

Read `sample-map.json` and `sample-frontier.json` at R0. The rehearsal record preserves context from the pilot, compares alternatives and traces the expected ready sets. The ranking exercise provides a tiny labeled reading list and hypothetical outputs. The latter two records illustrate design choices and have no standing as Lattice schemas, API payloads, authorizations or test results. Keep the whole set outside any project's live `lattice/` directory.

## Maintaining the guide

The introduction above, the numbered chapters and the example files are the editable sources. Rebuild the combined Markdown and ZIP together after editing. The archive contains the guide, chapters and example data inside one `evolution/` folder. All external references are optional reading. The guide contains the full examples for offline use.

<details>
<summary>Rebuild both editions from the repository root with Python 3</summary>

```python
from pathlib import Path
import re
import zipfile

root = Path("evolution")
src = root / "project-intelligence"
chapters = sorted(src.glob("[0-9][0-9]-*.md"))
examples = sorted((src / "examples").glob("*.json"))
guide = root / "Lattice-Project-Intelligence.md"
archive = root / "Lattice-Project-Intelligence-Docs.zip"
intro = (root / "README.md").read_text(encoding="utf-8").split("## Reading paths")[0]
pages = [p.read_text(encoding="utf-8").strip() for p in chapters]
titles = [p.splitlines()[0][2:] for p in pages] + ["Example records"]
toc = ["## Contents"] + [
    f"{i}. [{t}](#{t.lower().replace(' ', '-')})"
    for i, t in enumerate(titles, 1)
]
parts = [intro.strip(), toc[0] + "\n\n" + "\n".join(toc[1:])]
parts.extend(re.sub(r"^(#+) ", r"#\1 ", p, flags=re.M) for p in pages)
parts.append("## Example records\n\nSynthetic data for the store rehearsal and ranking exercise. "
             "These records have no authority in a live project.")
for p in examples:
    fence = chr(96) * 3
    parts.append(f"### {p.name}\n\n{fence}json\n{p.read_text(encoding='utf-8').strip()}\n{fence}")
guide.write_bytes(("\n\n".join(parts) + "\n").encode("utf-8"))
with zipfile.ZipFile(archive, "w") as bundle:
    for p in [guide, *chapters, *examples]:
        entry = zipfile.ZipInfo(p.as_posix(), (2026, 12, 18, 0, 0, 0))
        entry.create_system = 3
        entry.external_attr = 0o100644 << 16
        bundle.writestr(entry, p.read_bytes(), compress_type=zipfile.ZIP_DEFLATED)
```

</details>
