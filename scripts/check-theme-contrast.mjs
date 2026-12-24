// Static opaque sRGB pairs installed by GPUI. This does not sample windows or system themes.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const read = p => readFileSync(new URL('../' + p, import.meta.url), 'utf8');
const { supplied, proposed_dark: dark } = JSON.parse(read('design/tokens.json')).colors;
const source = read('apps/desktop/src/theme.rs');
const colors = Object.fromEntries([...source.matchAll(/pub const (\w+): u32 = 0x([0-9a-f]{6});/g)]
  .map(([,k,v]) => [k, '#' + v.toUpperCase()]));
const assignments = Object.fromEntries([...source.matchAll(/theme\.(\w+) = color\((\w+)\);/g)]
  .map(([,k,v]) => [k, colors[v]]));
for (const [key, expected] of Object.entries({BACKGROUND:supplied.neutral,PRIMARY:supplied.primary,
  SECONDARY:supplied.secondary,SUCCESS:supplied.tertiary,PANEL:dark.surface_panel,RAISED:dark.surface_raised,
  TEXT:dark.text_primary,TEXT_SECONDARY:dark.text_secondary,MUTED:dark.text_muted,ERROR_TEXT:dark.text_error,
  SUCCESS_TEXT:dark.text_success,WARNING_TEXT:dark.text_warning,SELECTION:dark.selection_background,BORDER:dark.border_default})) {
  assert.equal(colors[key], expected, key);
}
function luminance(hex) {
  assert.match(hex, /^#[A-F0-9]{6}$/);
  const c = hex.slice(1).match(/../g).map(x=>parseInt(x,16)/255)
    .map(x=>x<=0.04045 ? x/12.92 : ((x+0.055)/1.055)**2.4);
  return 0.2126*c[0]+0.7152*c[1]+0.0722*c[2];
}
function ratio(fg,bg) {
  const a=luminance(fg), b=luminance(bg);
  return (Math.max(a,b)+0.05)/(Math.min(a,b)+0.05);
}
const pairs = [];
function check(label, fg, bg) {
  const contrast = ratio(fg,bg);
  pairs.push({label,fg,bg,contrast});
  assert(contrast>=4.5, label+' below 4.5:1');
}
for (const [fg,bgs] of [
  ['foreground',['background','input','selection','list_hover','list_active']],
  ['muted_foreground',['muted']], ['accent_foreground',['accent']],
  ['button_foreground',['button','button_hover','button_active']],
  ['button_primary_foreground',['button_primary','button_primary_hover','button_primary_active']],
  ['button_danger_foreground',['button_danger','button_danger_hover','button_danger_active']],
  ['success_foreground',['success']], ['secondary_foreground',['secondary']],
  ['popover_foreground',['popover']], ['sidebar_foreground',['sidebar']], ['sidebar_accent_foreground',['sidebar_accent']],
]) for (const bg of bgs) check(fg+'/'+bg, assignments[fg],assignments[bg]);
console.log(JSON.stringify({scope:'Token identity and installed opaque foreground/background pairs; not native pixel or accessibility verification.',
  reference:'https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html', pairs,
  purpleOnNeutralDecorationOnly: ratio(colors.SECONDARY,colors.BACKGROUND)},null,2));
