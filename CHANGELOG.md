# Changelog

Versions are lockstep across the host and the three clients; the protocol has its own version
(`PROTOCOL_VERSION`, currently 1).

## 0.8.0 — 2026-12-22

The host moves to gpui-kit 1.1.0 on Zed's official GPUI; `PROTOCOL_VERSION` stays 1.

- gpui-kit 1.1.0 (from 0.11.0), which moves from gpui-pre to Zed's official GPUI 0.3.0. Building
  the host now needs Rust 1.100.1 (was 1.99.1). Release host: 15.9 MB (−2.8 %).
- Each `Rating` star is now gpui-kit's own toggle button with its own Tab stop, named "Rate N out
  of M"; Enter or Space on a star sends the `change` its click sends. The host's single stop with
  arrow keys, Home and End is gone. Name a whole rating with `a11y` (`group` role and a `label`).
- `Label` with `highlight` is drawn again when the text has a character that changes length when
  lowercased (such as the Kelvin sign); gpui-kit fixed the crash the host used to avoid.
- Two sibling `Label`s no longer crash a debug host or lose one of them to the screen reader.
- Known issue, new in gpui-kit 1.1.0: each `Table` node created and removed keeps ~2.4 KB (also
  when hidden). The `Tree` leak is unchanged. Apps that create and drop many of them should reuse
  them.

## 0.7.0 — 2026-11-27

The host moves to gpui-kit 0.11.0, and Python and React create any node type the host knows;
`PROTOCOL_VERSION` stays 1.

- Python has a public `app.create(type, /, **props)`, and React builds any string element with
  `app.create`, so a node type the host adds later works from both without a client update (Node
  and Go already could). An element type the host does not know comes back as an `unknown_type`
  error instead of a client exception.
- gpui-kit 0.11.0 (from 0.9.0, gpui-pre 0.3.14). The host uses `jiff` instead of `chrono` for
  dates and times; the wire formats (`YYYY-MM-DD`, `HH:MM`, `HH:MM:SS`) do not change.
- `Slider` and `Tabs` take gpui-kit's own Tab stop and keys instead of the host's, which left
  them with two stops. In `Tabs` the arrow keys now move the focus and Enter or Space chooses
  the tab (before, an arrow chose it); `Slider` also takes PageUp and PageDown. The `a11y.label`
  of a `Tabs` names a group around the bar.
- A `Table` no longer scrolls to a `selected` row set by the app (arrow keys still do).
- On quit the host waits for gpui to remove the system notifications shown with no window open
  (gpui-pre 0.3.14 makes that removal a task, which other platforms may run later).
- Known issue, unchanged in gpui-component 0.11.0: each `Tree` node created and removed keeps
  ~2 KB. Apps that create and drop many Trees should reuse them.

## 0.6.0 — 2026-11-06

Apps name themselves on system notifications, and a faster, leaner host; `PROTOCOL_VERSION`
stays 1.

- `hello` may name the app: `{"op":"hello","protocol":1,"app":{"id":"Acme.Notes","name":"Notes"}}`.
  Windows shows `name` on the app's system notifications instead of `gpui-bridge`, and `id`
  groups its windows on the taskbar. The clients take it as an option: `createApp({ app })`
  (Node, React, txiki), `App(app=...)` (Python), `AppOptions.App` (Go). `PROTOCOL_VERSION`
  stays 1: an older host ignores the field.
- `app.icon` (an image file) is the icon on those notifications; the host registers it on
  Windows next to the name.
- A `hello` the host cannot read is answered with `invalid_json` and the host exits; before,
  it was ignored and the client waited until its handshake timeout.
- Faster commits in a window: after each commit the host walked the window's tree about 25
  times (once per stateful component type) to keep its Inputs, Selects, dialogs… in step. It
  now walks it once, and not at all when the commit only changed props other than `class`
  (live data). With 20 000 nodes that was ~10 ms per commit; it is now ~1 µs for live data on
  text rows, and 2–5 ms when the commit changes the tree's shape.
- Faster parsing: each line goes straight to its typed message instead of through a generic JSON
  value first (the slow path now only explains a line that fails, so errors are unchanged).
  Applying 50 000 nodes (`benchmarks/tree.mjs`) went from 143–156 ms to 57–71 ms.
- `animate-spin` and `animate-pulse` loops draw at 30 frames/s instead of 60 (transitions keep
  60). Every frame of a loop redraws the whole window, so a spinner in a window of 2 000 nodes
  now costs ~27 % of a core instead of ~54 %.
- Memory leak fixed: removing an `Image` or `Attachment` with `data` (or emptying its `data`)
  left the decoded image in GPUI's cache and its texture in the window's atlas, ~9 KB for a small
  icon and far more for a photo. Both are freed now, as they are when a `src` file is reloaded.
- A `tray` message without `icon` (a tooltip or menu update) no longer reads and decodes the
  icon file again on the main thread, as PROTOCOL section 11 already said.
- New `benchmarks/churn.mjs` + `soak.ps1`: create and remove stateful nodes for minutes while
  printing the host's memory, which must stay flat.
- Known issue: each `Tree` node created and removed keeps ~2 KB, inside gpui-component 0.9.0 (its
  row closure holds its own state). Apps that create and drop many Trees should reuse them.

## 0.5.0 — 2026-11-06

App icons, icon buttons and a smaller host; `PROTOCOL_VERSION` stays 1.

- gpui-kit 0.9.0 (gpui-pre 0.3.11).
- `icons` registers the app's own SVG icons, usable in `Icon` and every `icon` prop
  (PROTOCOL §29); `icons(...)` in Node and Python, `Icons(...)` in Go.
- `Button` takes an `icon`; without a `label` it is an icon-only button named by its `tooltip`.
- A `Toggle`'s `label` names it for a screen reader.
- The release host is built for size (`opt-level = "s"`): about 28 % smaller (21.8 MB → 15.6 MB),
  with work on very large trees 13–26 % slower and no change for usual windows.

## 0.4.2 — 2026-11-05

Host fixes; `PROTOCOL_VERSION` stays 1.

- Maximizing, entering fullscreen and restoring a window report `resize` with the current
  bounds; nothing is reported while the window is minimized (#14).
- A component with `a11y` and a relative size (`flex-1`, `w-full`) fills its row: the
  accessibility wrapper repeats the node's size classes (#16).
- PROTOCOL §14 documents the harmless `RefCell already borrowed` log of `notify` with
  `system: true` and a window open, and the "Access is denied" of a restricted launch token (#15).
- A tray update that Windows refuses because the host runs at low integrity (its `.exe` in a
  folder labelled Low) says so in its warning; PROTOCOL §11 documents the case (#6).

## 0.4.1 — 2026-11-05

Host fixes and three additions; `PROTOCOL_VERSION` stays 1.

- `NumberInput` draws its `value`, at `create` and through `setProps` (#5).
- A text input created before its window opens, or kept while the window is closed and opened
  again, shows its `value` (#11).
- Closing stdin ends the host when no window is open, with or without a tray; the tray icon is
  removed first (#7).
- `notify` with `system: true` works with no window open: notification center only, clicks not
  reported (#8).
- Classes `mt-|mr-|mb-|ml-{n}` (#10).
- Window option `visible` (Windows only): `false` hides the window (no taskbar button or
  Alt+Tab), `true` shows and focuses it; an action like `minimized`, and the window keeps its
  state. Typed in Node, React and Go (#9).

## 0.4.0 — 2026-11-04

Every addition is a new class, an optional prop or a new event, so `PROTOCOL_VERSION` stays 1:
an older host ignores the new props and classes (with a warning on stderr) and never sends the
new events.

- Free positioning on `div`: `absolute`, `relative`, `left-|top-|right-|bottom-` with `[Npx]`
  (negatives allowed) or the spacing scale, and `w-[Npx]`/`h-[Npx]` (PROTOCOL.md §8). Position
  classes on other node types are dropped with a warning.
- Dragging in the host: `drag: true` on an absolute `div` lets the user move it inside its
  parent with no round trip to the client; `magnetic` (`true` = 8 px) snaps it to the parent's
  inner edges and to `drag` siblings. `dragEnd {x, y}` reports whole px for `left-`/`top-`, and
  the dropped position wins over the classes until a `setProps` carries `class` (PROTOCOL.md §5
  and §9, `conformance/drag.txt`).
- Dropping a node on a zone: `dragData` (a string) on a `div` carries a see-through copy of it to
  a `dropTarget` `div`; `drag-over:` styles the zone under the pointer, and the innermost zone
  gets `dropNode {data, x, y}` (PROTOCOL.md §5 and §9, `conformance/drop-node.txt`). A free drag
  never lands on a zone.
- Node and React type `drag`, `magnetic`, `dragData` and `dropTarget`, with `dragEnd` and
  `dropNode` (`onDragEnd`, `onDropNode` in React). Python and Go take them as they are.
- Classes: `bg-gradient-to-{t|tr|r|br|b|bl|l|tl}` with `from-`/`to-` theme colors,
  `shadow-sm|md|lg|xl|2xl` and `shadow-{color}` (a glow), `text-2xl|3xl|4xl`, and `bg-dots` (a
  dotted background) (PROTOCOL.md §8).
- `windowControl` areas work on Linux and macOS: a `drag` area moves the window and a double
  click zooms it; `minimize`, `maximize` and `close` act on click, and `close` ends in
  `windowClosed` (PROTOCOL.md §5).
- Linux: on a Wayland compositor without server-side decorations (WSLg, GNOME) a normal window
  now has a title bar with its title and buttons; a `frameless` window asks for client-side
  decorations. On X11 without a compositing manager the window manager keeps its own frame
  (PROTOCOL.md §3).
- New example `examples/monitors.ts`: screens dragged and snapped on a dotted canvas, and
  "Turned off" chips dropped on it.
- Known limits: React cannot put a dragged node back by re-sending the same `class`; the host
  does not stop dragged nodes from overlapping; nodes cannot be moved with the keyboard or a
  screen reader; while anything is dragged, GPUI redraws the whole window on every move. macOS
  is still untested in a real window, and the hosts are not code-signed.

## 0.3.0 — 2026-10-31

Every addition is a new node type or an optional child node, so `PROTOCOL_VERSION` stays 1: an
older host answers `unknown_type` to the new nodes and nothing else changes.

- Go client (`packages/client-go/`, module `github.com/InDIOS/gpui-bridge/packages/client-go`,
  package `gpuibridge`), standard library only. Its first version is tagged
  `packages/client-go/v<version>` by `release.yml`.
- The GitHub release of each version carries the three host binaries and `SHA256SUMS`: Go
  modules are source only, so a Go program downloads its host from there.
- PROTOCOL.md: a rejected `create` leaves no node (§4); what a client checks against the
  transcripts (§9).
- New node `Canvas`: the client draws with `rect`, `line` and `path` commands in theme colors, and
  gets `pointerDown` with the point local to the canvas (PROTOCOL.md §20). `canvas()` in Node,
  `<Canvas onPointerDown>` in React, `app.canvas()` in Python and `App.Canvas` in Go.
- New node `Command`: a command palette over sections of entries (Sidebar's shape plus
  `keywords` and `checked`); it filters by the query itself and reports `confirm` with the
  entry's `id` (PROTOCOL.md §21). Inside a `Dialog` it is a modal palette. `command()` in Node,
  `<Command onConfirm>` in React, `app.command()` in Python and `App.Command` in Go.
- New node `Settings`: pages of grouped fields (`switch`, `checkbox`, `input`, `dropdown`,
  `number`) with a searchable sidebar; the host keeps each value the user sets and reports
  `change` with `{key, value}` (PROTOCOL.md §22). `settings()` in Node, `<Settings onChange>` in
  React, `app.settings()` in Python and `App.Settings` in Go.
- Seven simple nodes: `Toggle`, `DropdownButton`, `Label`, `Empty`, `Shimmer`, `InputGroup` and
  `Clipboard` (PROTOCOL.md §23).
- Four overlays: `AlertDialog` and `Sheet` (window layers like `Dialog`), `Popover` and
  `HoverCard` (PROTOCOL.md §24).
- Four form controls that keep their value in the host and report `change`, synced or
  `controlled` like `Select`: `DatePicker`, `TimeField`, `ColorPicker` and `Combobox`
  (PROTOCOL.md §25).
- Chat: `Bubble`, `Message` with `MessageHeader` and `MessageFooter` child nodes, `Marker`,
  `Attachment`, `MessageScroller` (anchored to the bottom, variable row height) and
  `Questionnaire` (PROTOCOL.md §26).
- `List` with `ListItem` rows: search, keyboard, `loadMore` near the end, rows named for screen
  readers from `a11y.label` (PROTOCOL.md §27).
- `Dock` with `DockPanel` children: panels the user drags into tabs and splits; the host owns the
  layout (in memory), `closable` panels report `close` (PROTOCOL.md §28).
- Slots as child nodes: `AccordionItem` inside `Accordion`, `DialogFooter` inside `Dialog` and
  `AlertDialog`, `StatusBarLeft` and `StatusBarRight` inside `StatusBar`. When present they win
  over the text props: `items` is ignored, and `okText`/`cancelText` are ignored (the footer's
  buttons send their own `click`; Escape, the close button and a click outside still send
  `cancel`).
- Keyboard and screen readers: `Slider`, `Rating`, `Tabs` and `Pagination` are Tab stops that
  move with the arrow keys, and the host sets their role and value; each enabled `AccordionItem`
  title is a named button that Enter and Space toggle. These new Tab stops change the focus order
  of existing windows. Dock tab titles and `Accordion` `items` titles are named for readers.
- The host is built on gpui-kit 0.8.1 (a text field's accessibility now sits on the element that
  takes focus).
- Known limits: `frameless` windows are only usable on Windows (window controls are a no-op on
  macOS and Linux, and on Wayland without server-side decorations every window comes without a
  frame); the hosts are not code-signed.

## 0.2.0 — first public release

- First publication: npm (`gpui-bridge`, `gpui-bridge-react` and the three platform packages)
  and PyPI (`gpui-bridge`, one wheel per platform: Windows x64, macOS arm64, Linux x64).
- Window props: initial position (`x`, `y`), minimum size (`minWidth`, `minHeight`), `minimized`, and
  opt-in window events (`focus`, `blur`, `resize`, `move`, `visibility`).
- New nodes: `Tree`, `Diff`, `Carousel`, `Sidebar`, `Chart` (`line`, `bar`, `pie`, with `xTicks`
  and `yTicks`) and `Tab` inside `Tabs` (tabs made of nodes; `Tabs` without children works as
  before). `Tabs` takes the `folder` variant.
- The npm platform packages are scoped: `@indios/gpui-bridge-win32-x64`,
  `@indios/gpui-bridge-darwin-arm64` and `@indios/gpui-bridge-linux-x64` (npm's spam filter
  rejected the unscoped names). `gpui-bridge` and `gpui-bridge-react` keep their names.
- The host is built on gpui-kit 0.8.
- The Linux wheel is tagged with the glibc it was built against (`manylinux_2_35_x86_64`), not
  `manylinux2014`, which promised a glibc the host does not run on.
- `release.yml` runs the whole CI on the three systems and publishes with GitHub OIDC trusted
  publishing (no npm or PyPI tokens).
- Protocol version stays at 1.

## 0.1.0 — repository layout

- Monorepo: Cargo workspace at the root (with `[profile.release]`), pnpm workspace with a single
  lockfile, `packages/` for the host and the clients, `docs/` for the documents.
- Host compiled once and staged into the packages that ship it (`scripts/stage-host.mjs`,
  `bin/host.json`); `prepack` and the wheel builder no longer compile.
- Clients resolve the host by walking up to `target/{debug,release}`, so moving a package cannot
  break them; `gpui-bridge-host --version` added for packaging checks.
- One npm package per platform (`gpui-bridge-win32-x64`, `gpui-bridge-darwin-arm64`,
  `gpui-bridge-linux-x64`) carries the host binary; `gpui-bridge` pulls the one for the machine
  in as an optional dependency and its clients declare no `os`/`cpu`. `defaultHostPath()`
  reports the host a Node app resolved.
- Python wheels are tagged with the platform they carry their host for (`py3-none-win_amd64`,
  `py3-none-macosx_11_0_arm64`, `py3-none-manylinux2014_x86_64`), and the package metadata has a
  README, license and classifiers for the three systems.
- The host builds and its tests run on Windows, macOS and Linux (CI matrix of the three).
- Examples consume the packages by name through the workspace; React examples moved to
  `examples/react/`; `pnpm dev <name>` runs any example with the repository host.
- Docs: `CONTRIBUTING.md`, `docs/RELEASING.md`, ADR 0001 and a README per package.

Earlier development is described phase by phase in [`docs/HISTORIAL.md`](https://github.com/InDIOS/gpui-bridge/blob/main/docs/HISTORIAL.md).
