# jGE

A small, native Ject editor. Edit Ject files across tabs, check or run the active file, and read the results without leaving the window. The interface is written in Ject and rendered by Brockmann through JGUI; a small Rust extension handles document I/O. There is no Python backend.

![Native offscreen capture of jGE with the project sidebar and keyboard navigation command in More](docs/editing.png)

*Offscreen native render; not a live desktop capture.* See the [design notes](docs/design.md).

## Install on Linux

You need Ject 1.0, Cargo/Rust, Git, and a working graphics driver. Native file dialogs use your desktop’s XDG FileChooser portal. Clone this source repository, then run:

```sh
ject install --locked
ject run -- "$(command -v ject)"
```

The manifest pins JGUI 0.15.0 and explicitly trusts its native module. Review the source before building or running native packages.

- **Tabs:** open up to eight documents. Switching tabs preserves each buffer’s edits, caret, selection, and undo history. A dot marks modified tabs. Closing a tab or quitting asks you to resolve unsaved changes; **Keep editing** cancels the close.
- **Save / Save As:** stage and synchronize UTF-8 before replacing the file. Detect changes already made on disk, retain typical permission bits, and never replace a different existing file through Save As. Save As requires a fresh filename. Regular `.ject` files up to 1 MiB are supported; symbolic links are rejected. Uniform CRLF is preserved when editing.
- **Files:** toggle with Ctrl+B and choose a folder to list and filter its Ject files. Opening a folder never runs it. Hidden paths, symbolic links, build output, and non-Ject files are skipped. The file list is bounded and may omit sources in large or deeply nested folders.
- **Check (F6):** ask Ject’s language server to check the current buffer, even before saving. Choose a problem to jump to source. Edits invalidate stale results. Multi-file changes in other unsaved tabs are not included yet.
- **Run (F5) / Stop (Ctrl+Shift+R):** Run operates on a saved document. **Run is not a sandbox**; code runs with your permissions. Output arrives when the command completes. Native dialogs and runner are Linux-only in this version.
- **Ject REPL:** start a persistent, separate Ject session, evaluate one line at a time, and refresh for new output. Use a fresh private working directory and clean environment, not the opened project. This is not a security sandbox. Ending the session clears its output and temporary history.
- **Editor:** familiar file actions use Lucide icons with tooltips and accessible names; the Run and Check actions stay labeled. The gutter tracks visible source lines, the active line is marked, and the editor resizes when you show or hide output. Go to line accepts Enter; the REPL input also submits with Enter.
- **Find:** Ctrl+F opens case-sensitive Find; Enter or F3 selects the next match, and Shift+F3 selects the previous one. Search wraps through the file without changing the source or undo history.
- **Editing:** Tab advances to the next four-column stop or indents the selection. Shift+Tab outdents, and Enter keeps the current indentation. Ctrl+M switches Tab between editing and moving focus; the same switch is in More.
- **Keyboard:** Ctrl+N / O / S for files, Ctrl+W to close the active tab, Ctrl+Shift+S for Save As, Ctrl+G for Go to Line, Ctrl+Shift+O for output, F6 to check, F5 to run, and Ctrl+Shift+R to stop. Undo/redo, cursor and selection stay native.

![jGE Find selecting one match while keeping the full source visible](docs/find.png)

*Find shown in an offscreen native capture.*

## Verify

```sh
ject check
ject test
ject run -- --smoke
cargo test --locked --manifest-path native/Cargo.toml
JGE_TEST_JECT="$(command -v ject)" cargo test --locked --manifest-path native/Cargo.toml real_ject_repl -- --ignored
```

The checked-in Rust ABI SDK is vendored from the Ject v1.0 generation; it remains under the upstream MIT license in this repository. Ject itself is not modified.
