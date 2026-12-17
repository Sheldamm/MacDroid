# Design direction for the Shell Bot page

This is the direction for `docs/index.html`, the page at sheldamm.github.io/MacDroid.

Reading this as: a one-page home for a small open-source desktop pet, for Linux desktop users, in MacDroid's own Night look, dial ENERGY 2 / RHYTHM 2 / MOTION 2.

## Choices and why

- The page is dark to match MacDroid's Night wallpaper and Shell Bot's glowing white eyes, which are drawn for a dark background. There is no theme toggle, because the screenshots and GIFs are dark too.
- Background #0e1320 and the picture frames #161d2e come from the Night wallpaper. The one accent is MacDroid's teal, #2bc4a8, the same teal as the theme's selections and zoom button. It is used for links, list markers and the Copy button only.
- The typeface is `system-ui`, so nothing has to download, and the text looks like the rest of each visitor's desktop. Monospace is used only for the install command.
- The focal point is Shell Bot and the install command at the top. Everything below shows what it does.
- The only motion is the two GIFs, which show the real program at work. With "reduce motion" turned on, they are replaced by still frames.
- The sections change shape on purpose: two screenshots side by side, a plain list, the shelf picture next to its text, then full-width pose sheets.
- What makes the page MacDroid's own: Shell Bot, the squircle eyes and teal from the theme, and real screenshots.

## Checks

Contrast was measured with the antislop contrast checker: dim text on the picture frames 6.78:1, teal on background 8.44:1, button text on teal 7.02:1 (hover 8.82:1), command text 16.56:1. All pass WCAG AA.
