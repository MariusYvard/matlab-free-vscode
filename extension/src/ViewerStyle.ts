// Scoped to script-enabled figure and diagram documents.
export const viewerStyle = `
body {
    --paper:var(--vscode-editor-background,#fff); --ink:var(--vscode-foreground,#172740);
    --muted:color-mix(in srgb,var(--ink) 70%,var(--paper));
    --line:color-mix(in srgb,var(--ink) 13%,var(--paper));
    --wash:color-mix(in srgb,var(--paper) 95%,#4777b4);
    --accent:#2563df; --green:#008575; --purple:#7653cd; --cyan:#087aaf;
    --tint:color-mix(in srgb,var(--accent) 10%,var(--paper));
    max-width:none; margin:0; padding:16px; background:var(--wash); color:var(--ink);
    font:13px/1.45 var(--vscode-font-family,system-ui,sans-serif);
    font-variant-numeric:tabular-nums;
}
body:is(.vscode-dark,.vscode-high-contrast,.dark) {
    --ink:var(--vscode-foreground,#e1e9fa); --paper:var(--vscode-editor-background,#161f2e);
    --accent:#79aaff; --green:#47d7bb; --purple:#b7a1ff; --cyan:#61c7fb;
}
body:is(.vscode-high-contrast,.vscode-high-contrast-light) {--line:var(--ink);--muted:var(--ink)}
* {box-sizing:border-box}
[hidden] {display:none!important}
body:has(.figures){padding:0}
.topbar,header,.actions,.layout,button,.mark,.zoom,footer,footer span,nav {display:flex;align-items:center}
.topbar {
    position:sticky;top:0;z-index:5;height:60px;background:var(--paper);
    border-bottom:1px solid var(--line);padding:0 22px;gap:10px
}
.topbar h1 {font-size:18px;font-weight:650;letter-spacing:-.4px;margin:0}
.source {border-left:1px solid var(--line);padding-left:14px;margin-left:4px;color:var(--muted)}
.source,h2,footer b {overflow:hidden;white-space:nowrap;text-overflow:ellipsis}
.actions {margin-left:auto;gap:4px;flex-shrink:0}
.icon,.interactive .icon {
    display:block;margin:0;width:17px;height:17px;stroke:currentColor;fill:none;stroke-width:1.75;
    stroke-linejoin:round;stroke-linecap:round;cursor:inherit
}
.icon.layers {color:var(--accent);width:24px;height:24px;flex-shrink:0;fill:var(--tint);stroke-width:2}
button,select {background:transparent;color:var(--muted);font:inherit;border-radius:6px;}
button {justify-content:center;min-width:30px;height:30px;padding:0;gap:6px}
button:hover {background:var(--wash);color:var(--ink)}
button:is([aria-pressed=true],[aria-expanded=true]) {color:var(--accent);background:var(--tint)}
button:focus-visible,canvas:focus-visible,.interactive svg:focus-visible,select:focus-visible {
    outline:2px solid var(--vscode-focusBorder,var(--accent));outline-offset:-2px
}
canvas:focus:not(:focus-visible),.interactive svg:focus:not(:focus-visible){outline:none}
.topbar button {font-weight:550;min-width:32px;height:32px}
button[data-action=link] {padding:0 10px}
.layout {gap:2px;background:var(--wash);border-radius:8px;padding:3px;margin-right:8px}
.layout button {height:28px}
.layout button[aria-pressed=true] {background:var(--paper);box-shadow:0 1px 4px #172a4a20}
#help {position:absolute;right:12px;top:94%;background:var(--paper);padding:16px 18px;border:1px solid var(--line);
    border-radius:12px;width:min(316px,95vw);box-shadow:0 8px 26px #14234125}
dl {display:grid;grid-template-columns:1fr auto;gap:10px;margin-bottom:0}
dd {margin:0;color:var(--muted)}
.notice {margin:12px 18px 0;color:var(--muted)}
.gallery {
    display:grid;gap:14px;padding:16px;grid-template-columns:repeat(var(--cols),minmax(0,1fr));
    grid-auto-rows:minmax(max(352px,calc((100vh - 78px)/var(--rows) - 14px)),auto)
}
.plot,.system {min-width:0;background:var(--paper);border:1px solid var(--line);
    border-radius:13px;box-shadow:0 2px 4px #17345106;overflow:hidden}
.plot {display:flex;flex-direction:column;container-type:inline-size}
header {padding:13px 15px 3px 17px;gap:10px}
h2 {min-width:0;font-size:16px;font-weight:630;letter-spacing:-.2px;margin:0}
small {font-size:12px;white-space:nowrap;color:var(--muted)}
.mark {width:30px;height:30px;flex-shrink:0;justify-content:center;color:var(--accent);
    background:color-mix(in srgb,currentColor 10%,var(--paper));border-radius:8px}
.mark.scatter {color:var(--green)}
.mark.surf {color:var(--purple)}
.mark.mesh {color:var(--cyan)}
.mark .icon {width:19px;height:19px}
.icon.scatter {stroke-width:3.4}
.plane,.stage {flex:1;position:relative;min-height:235px}
.stage canvas,.plane svg {position:absolute;inset:0;width:100%;height:100%;margin:0}
.plane {margin:24px 30px 44px 62px;min-height:145px;color:var(--muted);font-size:11px}
.plane:not(.matrix) svg {overflow:visible}
.plane path {vector-effect:non-scaling-stroke}
.plane .axis {font-size:12px;transform-box:fill-box;transform-origin:left center;transform:var(--marker-size)}
.plane .axis[text-anchor=end] {transform-origin:right center}
.positive::before,.negative::before {content:"";width:20px;border-top:2px solid var(--accent)}
.negative::before {border-top:2px dashed var(--green)}
.critical {color:#dc5d4e}
.plane .symbol {transform:var(--marker-size)}
.plane [data-spectrum] {cursor:crosshair}
.plane circle {transform-box:fill-box;transform-origin:center;transform:var(--marker-size)}
.plane span {position:absolute;white-space:nowrap;pointer-events:none}
.plane .x {top:calc(100% + 9px);transform:translateX(-50%)}
.plane .y {right:calc(100% + 9px);transform:translateY(50%)}
.matrix {margin-left:24px;margin-right:24px}
.scale {display:flex;align-items:center;justify-content:center;position:absolute;gap:8px;top:calc(100% + 9px);width:100%}
.scale i {width:52%;height:7px;border-radius:4px}
.marker {position:absolute;left:var(--point-x);top:var(--point-y);pointer-events:none;border-radius:50%;
    transform:translate(-50%,-50%);background:var(--accent);border:2px solid white;box-shadow:0 0 0 1px #192945;width:10px;height:10px}
.probe[hidden]+.marker {display:none}
.stage {overflow:hidden}
.zoom {border:1px solid var(--line);border-radius:8px;background:var(--paper);color:var(--muted);box-shadow:0 1px 4px #122e5308}
.stage .zoom {position:absolute;right:14px;bottom:12px}
.zoom button {height:27px;min-width:28px}
.zoom output {width:44px;text-align:center;font-size:11px;font-weight:550}
.probe {position:absolute;pointer-events:none;white-space:pre;line-height:1.65;padding:8px 12px;
    color:var(--ink);background:var(--paper);border:1px solid var(--line);border-radius:8px;
    box-shadow:0 3px 14px #0e254a25;font-size:12px;z-index:1}
footer {justify-content:center;flex-wrap:wrap;gap:6px 0;min-height:39px;border-top:1px solid var(--line);
    color:var(--muted);font-size:12px;padding:8px 6px}
footer span {padding:0 4%;gap:6px;max-width:100%}
footer span+span {border-left:1px solid var(--line)}
footer i {font-style:normal;opacity:.7}
footer b {font-weight:650;color:var(--accent)}
footer span:first-child b {color:#c84c46}
footer span:nth-child(2) b {color:var(--green)}
body:is(.vscode-dark,.vscode-high-contrast,.dark) footer span:first-child b {color:#ff968a}
[data-action=shrink],.solo [data-action=expand],.solo .layout {display:none}
.solo [data-action=shrink] {display:flex}
.solo .gallery,.column .gallery,.stack .gallery {display:flex;flex-direction:column}
:is(.column,.stack) .plot {height:clamp(355px,min(105vw,72vh),720px)}
.solo .plot,.gallery .plot:only-child {height:max(350px,calc(100vh - 92px))}
.stack .layout {display:none}
.component-info {padding:9px 0 11px;border-top:1px solid var(--line);color:var(--muted);overflow-wrap:anywhere}
.diagram [data-component]:is(:focus,:hover) rect {fill:var(--tint);stroke-width:2.5}
.diagram [data-component]:focus-visible {outline:2px solid var(--accent);outline-offset:3px}
.system {padding:0 15px;margin-top:12px}
.system svg[tabindex] {height:calc(100vh - 240px);min-height:260px}
select {max-width:100%;border:1px solid var(--line);background:var(--paper)}
@container (max-width:500px){
    footer span {padding:0 2%;gap:4px}
    header {padding:10px 10px 2px;gap:7px}
    h2 {font-size:15px}
}
@container (max-width:390px){
    footer {font-size:11px}
    footer span {gap:3px;padding:0 5px}
    header .actions {gap:0}
    header small {font-size:11px}
    .plane .minor {display:none}
}
@media (max-width:650px){
    .topbar {padding:0 12px;height:52px;gap:7px}
    .gallery {padding:8px;gap:10px}
    [data-action=link] span {display:none}
}
@media (max-width:360px) {
    .source,header small {display:none}
    button[data-action=link] {padding:0}
}
body:has(.models) h1 {margin:0 0 15px;overflow-wrap:anywhere}
.sim-controls,.readings,#samples,#signals {display:flex;align-items:center;flex-wrap:wrap;gap:10px}
.sim-controls {align-items:end}
.sim-controls label {display:grid;gap:4px;max-width:100%;color:var(--muted);font-size:12px}
.sim-controls input,.sim-controls select {height:33px;padding:4px 8px;border:1px solid var(--line);border-radius:7px;
    background:var(--paper);color:var(--ink);font:13px system-ui}
.sim-controls input {width:105px}
.bindings {display:flex;align-items:end;gap:12px;flex-wrap:wrap;margin-top:12px;border-top:1px solid var(--line);padding-top:10px}
.bindings label {display:grid;gap:4px;color:var(--muted);max-width:100%;overflow-wrap:anywhere}
.bindings input {width:102px;height:32px;color:var(--ink);background:var(--paper);border:1px solid var(--line);border-radius:6px;padding:4px 8px}
#simulate {font-weight:600;background:#265cd6;padding:0 16px;color:white;height:33px;margin-left:auto}
#simulate:hover {background:#184fc6}
#simulate:disabled {opacity:.6}
#scope {background:var(--paper);border:1px solid var(--line);border-radius:12px;overflow:hidden}
#scope p,#status {font-size:12px;color:var(--muted);margin:10px 0}
#scope p {padding:0 16px}
#scope button {padding:0 9px}
#signals {margin:10px 16px 0;gap:6px}
#signals button {border-left:4px solid;border-radius:4px;font-size:12px;color:var(--ink);background:var(--wash);overflow-wrap:anywhere;height:auto;min-height:28px}
#signals button[aria-pressed=false] {opacity:.55;text-decoration:line-through}
#wave {height:clamp(210px,30vh,430px);cursor:crosshair;margin:0}
.readings {margin:0 16px;border-top:1px solid var(--line);padding-top:10px}
.readings output {font-weight:600}
#samples span {border-left:3px solid;padding-left:7px;overflow-wrap:anywhere}
.system p {margin:0;float:right;line-height:45px;color:var(--muted)}
.system nav {margin:8px 0;gap:8px}
.system svg[tabindex] {margin:0;clear:both;height:clamp(240px,55vh,800px)}
#scope:not([hidden])~.system svg[tabindex] {height:clamp(230px,31vh,520px)}
@media(max-width:540px){.system nav small,#range {display:none}.models {font-size:12px}}
`
