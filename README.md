# jGE

A small, native Ject editor. Edit Ject files across tabs, check or run the active file, and read the results without leaving the window. The interface is written in Ject and rendered by Brockmann through JGUI; a small Rust extension handles document I/O. There is no Python backend.

![jGE with two source tabs, one marked modified, and labeled Lucide controls, captured from the native Brockmann renderer](docs/toolbar.png)

*Offscreen native render; not a live desktop capture.*

## Install on Linux

You need Ject 1.0, Cargo/Rust, Git, and a working graphics driver. Native file dialogs use your desktop’s XDG FileChooser portal. Clone this source repository, then run:

```sh
ject install --locked
ject run -- "$(command -v ject)"
```

The manifest pins JGUI 0.14.0 and explicitly trusts its native module. Review the source before building or running native packages.

- **Tabs:** open up to eight documents. Switching tabs preserves each buffer’s edits, caret, selection, and undo history. A dot marks modified tabs. Closing a tab or quitting asks you to resolve unsaved changes; **Keep editing** cancels the close.
- **Save / Save As:** stage and synchronize UTF-8 before replacing the file. Detect changes already made on disk, retain typical permission bits, and never replace a different existing file through Save As. Save As requires a fresh filename. Regular `.ject` files up to 1 MiB are supported; symbolic links are rejected. Uniform CRLF is preserved when editing.
- **Check / Run / Stop:** operate on a saved document. **Run is not a sandbox**; code runs with your permissions. Check does not run code. Output arrives when the command completes. Open/Save dialogs and runner are Linux-only in this version.
- **Ject REPL:** start a persistent, separate Ject session, evaluate one line at a time, and refresh for new output. Use a fresh private working directory and clean environment, not the opened project. This is not a security sandbox. Ending the session clears its output and temporary history.
- **Editor:** the toolbar pairs Lucide icons with labels. The gutter tracks visible source lines, the active line is marked, and the editor resizes when you show or hide output. Go to line accepts Enter; the REPL input also submits with Enter.
- **Find:** Ctrl+F opens case-sensitive Find; Enter or F3 selects the next match, and Shift+F3 selects the previous one. Search wraps through the file without changing the source or undo history.
- **Keyboard:** Ctrl+N / O / S for files, Ctrl+W to close the active tab, Ctrl+Shift+S for Save As, Ctrl+G for Go to Line, Ctrl+Shift+O for output, and F5 to run. Undo/redo, cursor and selection stay native.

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
