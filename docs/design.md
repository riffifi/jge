# jGE workspace design

The source buffer is the main surface, not a card under a banner. There is no
redundant “jGE / SOURCE” row. The window has four jobs: open/navigate files,
edit the current file, see results, and show short factual feedback.

- **Toolbar:** file and search icons come first, then a separate Run/Stop
  icon pair, then text-only Files, More and Check. Every icon has a tooltip
  and an accessible name; the Run accent does not replace either. File and
  execution groups are visually spaced apart; availability comes from state,
  not from an ambiguous change of glyph.
  [Apple HIG: Toolbars](https://developer.apple.com/design/human-interface-guidelines/toolbars.md),
  [GNOME HIG: Tooltips](https://developer.gnome.org/hig/patterns/feedback/tooltips.html).
- **Workspace:** a collapsible file area belongs beside the editor. Tabs sit
  directly above source; Problems, Output, and REPL share one lower panel.
  [VS Code: User interface](https://code.visualstudio.com/docs/editing/getting-started/userinterface).
- **Hierarchy:** use spacing and surfaces to group related work; reserve the
  accent color for the main action and thin selection markers. Keep document
  metadata and save feedback in a quiet status bar.
  [NN/g: Visual Hierarchy](https://www.nngroup.com/articles/visual-hierarchy-ux-definition/).

These are design references, not evidence that the workspace has been user-tested.
