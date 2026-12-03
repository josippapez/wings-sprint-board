# Sprint board for Wings

Adds a list button to the Wings title bar that opens your team's current Azure DevOps sprint in the right sidebar: a small, read-only Azure Boards. The button shows how much is in progress and how much is blocked.

It also shows the work item of each pane's branch as a badge, opens a work item in a tab, adds a Sprint block to Project pages and a Work items section under each project. See [Work items](#work-items).

The board only reads. The one change the plugin makes is moving a branch's work item to its next state, when you click it on the badge or in the item tab. It never posts a comment or creates a ticket.

## The board

Every item of the current sprint in your team's areas, grouped by state in workflow order. Done work starts folded. Stories carry their tasks underneath, folded to a done count like 3/8. Each row shows the type's colour, the id, the title, who it's assigned to, and chips: **Blocked** when the Blocked By field names unfinished work, **PR** with the linked pull request's status where the checks read it, **!** when a board check flags the item, and the comment count.

Search by id or title, and filter by person (Everyone, Mine, Unassigned or anyone in the sprint) and type. Mine is whoever `az` is signed in as. The filters and what's folded are remembered.

Click a row for the item: its state, assignee, iteration, area, tags, parent, children, what blocks it, its pull requests, the description and acceptance criteria, and the discussion, oldest comment first. Item links open in the sidebar; **Open in Azure DevOps** opens the browser. Text from Azure DevOps is shown as text: formatting is rebuilt from paragraphs, lists and emphasis only, an image shows as a muted [image], and only Azure DevOps links open.

The list comes from the last board check, so it costs nothing to open. An item reads its details and comments when you open it (two calls) and each pull request after that, and keeps them until the board shows a newer revision of it.

## Work items

- **Branch badge.** A pane whose branch names a work item, like `feature/1234-login`, gets a badge with its state. Click it for the sprint, parent and assignee, to refresh it, open it in a tab or in Azure DevOps, and to move it to its next state.
- **Item tab.** A work item's description, acceptance criteria, comments, parent and children, and linked pull requests. Links in the text open in the browser.
- **Sprint block.** A block for Project pages: the work items of the sprint running now in the project's Azure DevOps project, a column per state. A click opens the item in a tab.
- **Work items section.** Under each project in Wings' sidebar: your unfinished work items in the current sprint that link to the project's repo or have a branch of it.

These read the project from the repo's Azure DevOps remote and need no setup.

## Set up

Open the sidebar and it works out what it can, reading only, then walks you through it a question at a time. Each step has the detected answer picked, says why it was picked, and shows an example from your sprint of what the answer does. **Next** (or Enter) goes on, **Back** keeps your answers, **Turn this check off** skips an optional check, and **Use detected for the rest** saves straight away. Settings opens the same steps later.

1. **Where is your board?** The organization and project, from the Azure DevOps repos open in your Wings panes.
2. **Which team's sprint?** Of the teams you're in, the one whose current sprint has the most items.
3. **Whose work do you follow?** You, as `az` is signed in. Add teammates you look after. This is for the board checks; the board's own filters don't depend on it.
4. **Stories and their tasks.** Stories come from the process's requirement types, tasks from the types under them. Optionally, which task types mark a story as your team's.
5. **Other work.** Types outside stories that count when one of your people has them or their title starts with a prefix.
6. **What blocks an item.** A text field holding the blocking ticket's number.
7. **Priority work.** The tag on the sprint's goal work.
8. **Work added after the sprint started.** The tags it must carry, and which types need points.
9. **Code review states,** in which an item should have an open pull request, and a title prefix for pull requests parked on purpose.
10. **Stale work.** Working days without a change.

Settings stay in Wings on your computer. Empty answers turn their check off.

## Board checks

The Checks tab lists problems on the board for your team's scope, each with a fix for you to apply.


In scope: stories with a scope child, their checked children, other matching items, and what they depend on (Blocked By tickets and the stories' Predecessor and Related links). A dependency gets the Blocked By and PR checks, and its fix is to ask its owner.

- **Blocked By not a ticket**: the field is set but doesn't start with a ticket number. A note starting "no ... ticket" alone is fine.
- **Blocked By resolved**: a ticket it names is closed.
- **Status behind the work**: a story in a Proposed state while a child has started, or in its first In Progress state while all its children are done.
- **Status ahead of the PR**: in a code review state with no open PR, or done while a PR is still active.
- **In progress, nobody on it**: an in-progress state with nobody assigned.
- **Stale**: in progress with no change for the set number of working days. Reported only.
- **Added without tags** and **Missing points**: items created after the sprint started.

States are grouped by their Azure DevOps category (Proposed, In Progress, Resolved, Completed), so any process works.

Not covered: an item that waits on unfinished work without saying so in Blocked By. Finding it means reading comments and judging them.

**Working on** lists each team member's open items in the sprint, with the goal tag and whether each is blocked. With a goal tag set, **Blocked with only lower-priority work** says whether everything a person owns is blocked or not goal work while no unassigned goal work is left to pick up, which is worth escalating.

The board is read when Wings starts, every 15 minutes, and on Refresh. A check takes from a handful to a few dozen `az` calls, a few seconds to a quarter of a minute.

## Needs

The [Azure CLI](https://learn.microsoft.com/cli/azure/install-azure-cli) with the `azure-devops` extension. When `az` isn't signed in, the sidebar has a Sign in button that runs `az login` and opens your browser.

## Claude

With Wings connected to Claude Code (Plugins, Claude Code, Connect), Claude gets `sprint-board__board_check`, which runs the same check and returns the findings, who is working on what, and the lower-priority test as text.

## Install

Wings installs a plugin folder straight from this repository: add it by its link, or drop the folder on the Wings window and turn it on in Plugins. The built modules are committed in `dist/native/`. It needs Wings 0.2.21 or later.

## Develop

The plugin is Rust built to WebAssembly, with no JavaScript. `rust/` is one crate with a feature for each frame the manifest names: `main` (`rust/src/main_frame.rs`) is the background check, the label and the tool Claude gets, and starts the work item badges and sections, `sidebar` (`rust/src/sidebar/`) is the sidebar page, and `item` and `sprint` are the item tab and the Sprint block. The work item features are in `rust/src/work_item/`. `rust/src/check.rs` is the board check, `rust/src/az.rs` what is read with `az`, `rust/src/settings.rs` the settings and `rust/src/state.rs` what main keeps in storage for the sidebar.

The crate depends on the `wings-plugin` SDK in the public Wings repository, at the commit in `rust/Cargo.toml`.

```sh
rustup target add wasm32-unknown-unknown
cargo test --manifest-path rust/Cargo.toml                  # the logic, on this computer
cargo test --manifest-path rust/Cargo.toml --features main
cargo test --manifest-path rust/Cargo.toml --features sidebar
cargo test --manifest-path rust/Cargo.toml --features item
cargo test --manifest-path rust/Cargo.toml --features sprint
sh build-rust.sh                                            # writes each frame to dist/native/
sh build-rust.sh --check                                    # fails if a committed module is out of date
```

Commit the rebuilt modules with the change: they are what Wings runs. A release is a tag like `v0.12.0`: the workflow attaches the package to a GitHub release.
