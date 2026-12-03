# Handheld tactics interface — 2026-11-22

The user requested menus closer to Advance Wars / Fire Emblem and GBA pixel art.
Use original code-drawn UI art with the existing woodland sprites and Pixel Operator fonts.

## Shared design

- `theme::MenuFrame` paints an opaque ivory window with stepped navy, ivory and blue
  borders. A hard offset shadow gives separation over the map. Frame geometry preserves
  the previous layout budgets; border meshes snap to physical pixels without feathering.
- Blue title ribbons, gold focus bars and an original two-frame pixel glove identify
  commands. `row_text` truncates long text before prices or portraits. Solid scrollbars
  use contrasting handles; touch targets remain at least 44 logical screen pixels.
- The landscape title menu has short commands and a separate contextual help window.
  Portrait keeps descriptions in the rows. The inactive Roguelike placeholder is omitted.
  The existing Alegreya title mark remains; interface headings and results use pixel type.
- Setup uses numbered tabs on phones, faction portrait frames and a blue Begin Battle
  button. Unselected commanders show passive traits; selected commanders show power details.
- Recruitment, saves, field commands, action menus and touch drawers use the same frames,
  selection treatment and title ribbons. Contextual buttons size to their labels.
- Forest menu backgrounds use palette bands, stepped tree silhouettes and square fireflies;
  setup adds a subdued tile grid. Battle terrain and sprites are unchanged.
- Transport inspection shows numbered passenger portraits and supplies, with a persistent
  cargo count on the map. In landscape, its larger card sits opposite the unit and above
  the controls. The keyboard cursor wins over a resting mouse; save toasts stay below menus.

## Review

Native screenshot review covered 667×240 and 750×320 landscape phones, 393×750 portrait,
and 1280×720 desktop. Screens included title commands/help, all setup tabs, recruitment with
insufficient funds, field menus/options, saves, touch drawers and victory/rematch.

Local scripts and images are in `.sprite-work/ui-handheld-20261122/` (ignored). These are
native viewport and touch-message checks; physical iPhone Safari remains the user's playtest.

## Portrait and touch follow-up — 2026-12-03

- The opening title uses the compact menu lettering size on phones.
- Browser and installed-app manifests allow portrait; cards reserve their frame and
  screen gutter before choosing a width. Narrow Intel pages stack army summaries.
  Setup tabs shorten to Armies / CO / Map when the full labels cannot fit.
- Recruitment previews before Recruit. Powers explain their effect before Activate.
  Bottom actions remain outside long lists; short field drawers scroll within the screen.
- Board touch orders use preview then a second tap, with a small instruction above the
  controls. Undo returns position and stamina; the action menu owns all undo inputs.
  Ready powers have a direct field tab, and ending a turn warns about troops and powers.
- Native review includes 320×568 portrait as well as 393×750, 750×320 and 667×240.
  Detailed checks and reproducible naval scenarios are in `skirmish-review.md`.
