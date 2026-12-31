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
#mat-browser{max-width:1024px;margin:auto}
#mat-browser nav{position:sticky;top:0;background:var(--wash);padding:10px 0}
#mat-browser input,#mat-browser select{background:var(--paper);color:var(--ink);border:1px solid var(--line);border-radius:6px;padding:8px;max-width:100%}
#mat-browser input{flex:1;min-width:170px}
#mat-browser form{display:flex;flex-wrap:wrap;align-items:center;gap:8px;margin:.7em 0}
#mat-browser form input{min-width:0;width:10em;padding:5px}
#mat-browser form label{display:inline-flex;flex-wrap:wrap;align-items:center;gap:5px;margin:3px 0;max-width:100%}
#mat-browser form button{display:inline-flex;height:auto;min-height:30px;padding:5px 10px;border:1px solid var(--line);color:var(--ink)}
#mat-browser form button:disabled{opacity:.55;cursor:progress}
#mat-browser form details{flex-basis:100%}
#mat-browser form summary{cursor:pointer;color:var(--accent)}
#mat-browser form output:not(:empty){flex-basis:100%;padding:5px 0;font-weight:600}
#mat-browser article{border:1px solid var(--line);background:var(--paper);border-radius:10px;padding:10px 16px;margin-bottom:12px;overflow-wrap:anywhere}
#mat-browser small{color:var(--muted)}
#mat-browser pre{margin:0;padding:8px;background:var(--wash)}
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
button[data-action=webgl] {padding:0 7px;border:1px solid var(--line);font-size:12px;font-weight:600}
button[data-action=webgl][aria-pressed=true] {border-color:currentColor}
.gpu-status {position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)}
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
.plane .axis {font-size:12px;transform-box:fill-box;transform-origin:left center;transform:var(--marker-size) scale(var(--zoom,1))}
.plane .axis[text-anchor=end] {transform-origin:right center}
.positive::before,.negative::before {content:"";width:20px;border-top:2px solid var(--accent)}
.negative::before {border-top:2px dashed var(--green)}
.critical {color:#dc5d4e}
.plane .symbol {transform:var(--marker-size) scale(var(--zoom,1))}
.plane [data-spectrum] {cursor:crosshair}
.plane circle {transform-box:fill-box;transform-origin:center;transform:var(--marker-size) scale(var(--zoom,1))}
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
.camera-reading{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)}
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
    header:has([data-action=webgl]) small {display:none}
    footer {font-size:11px}
    footer span {gap:3px;padding:0 5px}
    header .actions {gap:0}
    header small {font-size:11px}
    .plane .minor {display:none}
}
@media (max-width:650px){
    .topbar {padding:0 12px;height:52px;gap:7px}
    .gallery {padding:8px;gap:10px}
    [data-action=link] span,[data-action=follow] span {display:none}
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
.bindings input[type=text] {width:min(310px,70vw)}
.bindings input {width:102px;height:32px;color:var(--ink);background:var(--paper);border:1px solid var(--line);border-radius:6px;padding:4px 8px}
#simulate {font-weight:600;background:#265cd6;padding:0 16px;color:white;height:33px;margin-left:auto}
#simulate:hover {background:#184fc6}
#simulate:disabled {opacity:.6}
#scope {background:var(--paper);border:1px solid var(--line);border-radius:12px;overflow:hidden}
#scope p,#status {font-size:12px;color:var(--muted);margin:10px 0}
#scope p {padding:0 16px}
#scope button {padding:0 9px}
#scope header {flex-wrap:wrap}
#scope .actions {flex-wrap:wrap;max-width:100%;flex-shrink:1}
#measure {border:1px solid var(--line)}
#measure[aria-pressed=true] {border-color:currentColor}
#signals {margin:10px 16px 0;gap:6px}
#signals button {border-left:4px solid;border-radius:4px;font-size:12px;color:var(--ink);background:var(--wash);overflow-wrap:anywhere;height:auto;min-height:28px}
#signals button[aria-pressed=false] {opacity:.55;text-decoration:line-through}
#wave {height:clamp(210px,30vh,430px);cursor:crosshair;margin:0}
.readings {margin:0 16px;border-top:1px solid var(--line);padding-top:10px}
#scope .readings {overflow-wrap:anywhere}
#scope .readings strong {font-weight:600}
#scope #samples {min-width:0}
#samples .difference {display:block;color:var(--accent)}
#samples span {border-left:3px solid;padding-left:7px;overflow-wrap:anywhere}
.system p {margin:0;float:right;line-height:45px;color:var(--muted)}
.system nav {margin:8px 0;gap:8px}
.system svg[tabindex] {margin:0;clear:both;height:clamp(240px,55vh,800px)}
#scope:not([hidden])~.system svg[tabindex] {height:clamp(230px,31vh,520px)}
@media(max-width:540px){.system nav small,#range {display:none}.models {font-size:12px}}
.builder {background:var(--paper);border:1px solid var(--line);border-radius:14px;overflow:hidden;margin-bottom:16px}
.builder header,.builder .bar {display:flex;align-items:center;gap:10px;padding:12px 16px;flex-wrap:wrap}
.builder h2,.builder h3 {margin:0;font-size:15px;font-weight:600}
.builder header {border-bottom:1px solid var(--line)}
.builder .bar {padding-block:10px}
#guide,#notice,#total,.builder .placeholder {font-size:12px;color:var(--muted)}
#notice {margin-left:auto}
#guide {flex:1 1 270px;line-height:1.55}
.builder :is(button,input,select) {font:inherit}
.builder :is(input,select) {height:32px;background:var(--paper);border:1px solid var(--line);border-radius:6px;color:var(--ink);padding:0 9px}

.builder :is(#save-model,#toggle-library,#remove-block) {padding:7px 12px;border-radius:6px;font-weight:550}
#save-model {background:var(--tint);color:var(--accent)}
#toggle-library {background:var(--tint);color:var(--accent)}
#toggle-library[aria-expanded=false] {background:#235bdd;color:white}
#remove-block {background:transparent;color:var(--vscode-errorForeground,#be4040);border:1px solid var(--line);margin-top:16px;width:100%}
.builder .work {position:relative;display:grid;grid-template-columns:222px minmax(0,1fr) 192px;border-top:1px solid var(--line)}
#board {overflow:auto;height:var(--board-height);background-color:var(--wash);background-image:radial-gradient(var(--line) 1px,transparent 1px);background-size:20px 20px;background-position:10px 10px;background-attachment:local}
.builder .magnify {display:flex;align-items:center;gap:2px;background:var(--wash);border:1px solid var(--line);border-radius:8px;padding:2px}
.builder .magnify button {background:transparent;color:var(--ink);height:26px;padding:0 8px;font-size:12px}
.builder .magnify button:hover {background:var(--tint)}
#sheet {transform-origin:top left;position:relative;min-width:100%;min-height:100%}
#sheet .empty {position:absolute;top:80px;left:40px;color:var(--muted)}
#wires {position:absolute;inset:0;width:100%;height:100%;margin:0;color:var(--muted);overflow:visible}
#wires .wire,#wires .hit {fill:none;stroke:currentColor;stroke-width:2;stroke-linejoin:round}
#wires .hit {stroke:transparent;stroke-width:14;cursor:pointer}
#wires g:is(:hover,:focus) {color:var(--vscode-errorForeground,#c84949)}
#wires g:is(:hover,:focus) .wire {stroke-width:3}
#sheet .box {position:absolute;width:130px;height:64px}
#sheet .body {display:flex;flex-direction:column;justify-content:center;align-items:center;gap:4px;width:100%;height:100%;padding:5px 12px;background:var(--paper);color:var(--ink);border:1px solid color-mix(in srgb,var(--ink) 27%,var(--paper));border-radius:9px;box-shadow:0 3px 6px #0e23410a;touch-action:none;cursor:grab}
#sheet .body:active {cursor:grabbing}
#sheet .body:is(:hover,:focus-visible),#sheet .chosen .body {border-color:var(--accent);box-shadow:0 0 0 3px var(--tint)}
#sheet .body strong,#sheet .body span {max-width:100%;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
#sheet .body strong {font-weight:600}
#sheet .body span {color:var(--accent);font-size:12px}
#sheet .body[data-kind="Scope"] span {color:var(--green);font-size:20px;line-height:16px}
#sheet .pin {position:absolute;width:14px;height:14px;min-width:0;margin:-7px 0 0;padding:0;border:2px solid var(--accent);background:var(--paper);border-radius:50%;cursor:crosshair}
#sheet .in {left:-7px}
#sheet .out {right:-7px;background:var(--accent)}
#sheet .in.lit {background:var(--tint)}
#sheet .out.lit,#sheet .pin:is(:hover,:focus-visible) {background:var(--green);border-color:var(--green);box-shadow:0 0 0 5px color-mix(in srgb,var(--green) 20%,transparent)}
#tools {border-left:1px solid var(--line);padding:15px;overflow:auto;max-height:var(--board-height)}
#tools h3 {font-size:14px;margin-bottom:12px}
#tools label {display:block;margin:8px 0;color:var(--muted);font-size:12px}
#tools input,#tools select {width:100%;margin-top:3px;color:var(--ink)}
.builder {--board-height:clamp(390px,48vh,620px)}
#board.receiving {box-shadow:inset 0 0 0 2px var(--accent)}
#library {height:var(--board-height);background:var(--paper);border-right:1px solid var(--line);display:flex;flex-direction:column;min-width:0}
.no-library #library {display:none}
.no-library .work {grid-template-columns:minmax(0,1fr) 192px}
.find {padding:12px 12px 9px;border-bottom:1px solid var(--line);display:grid;gap:8px;align-items:center;grid-template-columns:1fr auto;font-weight:600}
.find small {color:var(--muted);font-variant-numeric:tabular-nums}
.find label {display:flex;gap:7px;align-items:center;padding:0 7px;background:var(--wash);border:1px solid var(--line);border-radius:7px;grid-column:1/3;color:var(--muted)}
.find label:focus-within {outline:1px solid var(--accent)}
.find label:focus-within kbd {display:none}
.find kbd {border:1px solid var(--line);border-radius:4px;padding:0 5px;background:var(--paper);font:11px/16px monospace}
.find svg {width:15px;flex-shrink:0;fill:none}
#query {width:100%;min-width:0;font:12px var(--vscode-font-family,system-ui,sans-serif);border:none;outline:0;box-shadow:none;background:none;padding:0}
#query::placeholder {color:var(--muted)}
#families {overflow-y:auto;overscroll-behavior:contain;padding:3px 8px 12px;scrollbar-width:thin}
.family {--group:var(--accent);padding-bottom:4px;border-bottom:1px solid var(--line)}
.family.f1 {--group:var(--purple)}
.family.f2 {--group:var(--green)}
.family.f3 {--group:var(--cyan)}
.family.f4 {--group:var(--purple)}
.family.f5 {--group:var(--ink)}
#levels {display:flex;align-items:center;gap:6px;flex-wrap:wrap;font-size:12px;padding:4px 16px 9px;color:var(--muted)}
#levels button {padding:3px 6px;background:var(--tint);color:var(--accent)}
#levels button:disabled {background:none;color:var(--ink);font-weight:600;cursor:default}
#levels:has(button:only-child) {display:none}
#open-child {display:block;background:var(--accent);color:white;padding:7px;border-radius:6px}
.family.f6 {--group:var(--green)}
#export-slx,#arrange,#copy-block {background:var(--tint);color:var(--accent);padding:7px 12px;border-radius:6px;margin-right:6px}
.builder .magnify button:disabled {opacity:.4;cursor:default}
#undo,#redo {font-size:19px;line-height:1}
.family summary {cursor:pointer;padding:9px 5px 7px;font-size:12px;font-weight:600;user-select:none}
.family summary::marker {color:var(--muted);font-size:10px}
.family small {float:right;color:var(--muted);font-weight:400;font-size:11px}
.family .tile {display:flex;gap:10px;justify-content:flex-start;background:none;color:var(--ink);font-size:12px;align-items:center;width:100%;text-align:left;padding:4px 5px;border-radius:7px;cursor:grab}
.family .tile:hover,.family .tile:focus-visible {background:var(--tint)}
.tile:active {cursor:grabbing}
.tile svg {width:32px;height:26px;flex-shrink:0;background:color-mix(in srgb,var(--group) 10%,var(--paper));border:1px solid color-mix(in srgb,var(--group) 21%,var(--paper));border-radius:6px;fill:none;stroke:var(--group);stroke-width:2;stroke-linecap:round;stroke-linejoin:round;padding:3px;pointer-events:none}
.tile b {margin-left:auto;font-size:17px;font-weight:400;line-height:1;color:var(--muted);opacity:.55}
.tile:hover b,.tile:focus-visible b {opacity:1;color:var(--accent)}
.tile span {flex:1}
#no-block {padding:22px 4px;color:var(--muted);text-align:center}
#clear-query {margin-top:10px;background:var(--tint);color:var(--accent);padding:6px 12px}
#block-links {display:grid;gap:6px;width:100%;min-width:0;padding-top:10px;border-top:1px solid var(--line)}
#block-links h3,#block-links p {margin:0}
#block-links button {text-align:left;justify-content:flex-start;background:var(--tint);color:var(--ink);padding:6px 8px;min-height:30px;height:auto;white-space:normal;text-wrap:pretty;overflow-wrap:anywhere;font-size:12px}
#block-links button:is(:hover,:focus-visible) {outline:1px solid var(--accent)}
@media(max-width:1050px){
 .builder .work {grid-template-columns:210px minmax(0,1fr)}
 .builder.no-library .work {grid-template-columns:minmax(0,1fr)}
 #tools {grid-column:1/-1}

 #tools {border-left:0;border-top:1px solid var(--line);display:flex;align-items:center;gap:10px;flex-wrap:wrap;padding:9px 14px}
 #tools h3,#tools label,#remove-block {margin:0;width:auto}
 #tools label {width:120px}
 #guide {flex-basis:100%}
}
@media(max-width:760px){
 .builder {--board-height:350px}
 .builder .work {grid-template-columns:minmax(0,1fr)}
 #library {position:absolute;inset:0 auto auto 0;width:min(254px,75%);box-shadow:4px 4px 14px #1431551a;z-index:3}
 #guide {flex-basis:240px}
 .builder .bar {padding:7px 10px}
 .builder header {padding:10px;gap:7px}
}

/* The figure and model tools share a compact workbench, including inside a split editor. */
.figures,.models{--trace:#0072bd;--accent:#086caa;--wash:color-mix(in srgb,var(--paper) 94%,#54718b)}
body:is(.vscode-dark,.vscode-high-contrast,.dark) :is(.figures,.models){--trace:#59bcf4;--accent:#74c6fa}
.figures .topbar{height:48px;padding-inline:16px;border-top:3px solid var(--accent)}
.figures .topbar h1{font-size:16px}
@media(max-width:420px){.figures .topbar{padding-inline:7px;gap:4px}.figures .topbar .source,.figures .topbar .layers{display:none}.layout{margin-right:0}}
.figures .gallery{gap:9px;padding:10px}
.figures .plot,.models .builder,.models .system,#scope{border-radius:4px;box-shadow:none}
.figures .plot header{padding:7px 12px;gap:8px}
.figures .mark{width:24px;height:24px;border-radius:4px}
.figures h2{font-size:14px}
.figures .plot:focus-within{border-color:var(--accent)}
.axis-tools{display:flex;align-items:center;gap:2px;flex-wrap:wrap;padding:3px 10px;
 background:var(--wash);border-block:1px solid var(--line);font-size:12px}
.axis-tools button,.figures .zoom button{border:1px solid transparent;border-radius:3px;min-width:28px;height:26px;padding:0 6px;gap:4px;color:var(--ink)}
.axis-tools button:hover{border-color:var(--line);background:var(--paper)}
.axis-tools button[aria-pressed=true]{border-color:color-mix(in srgb,var(--accent) 35%,transparent);color:var(--accent);background:var(--tint)}
.axis-tools .icon{width:15px;height:15px}
.axis-tools .angles,.factor{margin-left:auto;font-size:11px;color:var(--muted)}
.axis-tools .tone,.slice select{background:var(--paper);color:var(--ink);border:1px solid var(--line);font-size:12px;padding:3px}
.slice{background:var(--paper);border-bottom:1px solid var(--line);padding:8px 12px}
.slice .slice-controls{display:flex;align-items:center;gap:8px;font-size:12px;flex-wrap:wrap}
.slice button{color:var(--accent);height:24px;padding:2px 6px}
.slice input{accent-color:var(--accent);min-width:60px;width:25%;flex:1}
.slice svg{display:block;width:100%;height:64px;margin-top:5px;color:var(--accent);background:var(--wash);cursor:crosshair}
.slice .extent,.cell-readout{font-size:12px;color:var(--muted);overflow-wrap:anywhere}
.raster:focus-visible,.slice input:focus-visible{outline:2px solid var(--accent)}
.raster .matrix-region{fill:rgba(255,255,255,.13);stroke:var(--ink);stroke-width:3;stroke-dasharray:6 3;vector-effect:non-scaling-stroke}
.raster [data-current]{stroke:var(--ink);stroke-width:3;vector-effect:non-scaling-stroke;paint-order:stroke}
@media(max-width:850px){.topbar [data-action=inspect] span{display:none}}
@media(max-width:680px){.figures .topbar{height:auto;min-height:48px;flex-wrap:wrap;padding-block:4px}.figures .topbar .actions{flex-wrap:wrap;max-width:100%}}
.axis-tools button[data-view]{font-weight:550}
.plane:not(.matrix){outline:1px solid color-mix(in srgb,var(--ink) 57%,transparent);color:var(--ink)}
.plane .axis-grid{color:var(--muted)}
.plane.no-grid .axis-grid,.plane:has(svg.cropped) .axis-grid{display:none}
.plane:has(svg.cropped):not(.no-grid){background-image:linear-gradient(to right,var(--line) 1px,transparent 1px),linear-gradient(to bottom,var(--line) 1px,transparent 1px);background-size:var(--grid-x,25%) 25%}
.plane:not(.matrix) svg.cropped{overflow:hidden;cursor:grab}
.plane svg.cropped:active{cursor:grabbing}
.plane svg[data-spectrum]{touch-action:none}
.plane .probe{border-radius:3px;border-left:3px solid var(--accent);max-width:100%;white-space:pre-wrap;overflow-wrap:anywhere}
.plane:has(.probe:not([hidden]))::after,.plane:has(.probe:not([hidden]))::before{
 content:"";position:absolute;pointer-events:none;opacity:.5}
.plane:has(.probe:not([hidden]))::after{border-left:1px dashed currentColor;top:0;bottom:0;left:var(--probe-x)}
.plane:has(.probe:not([hidden]))::before{border-top:1px dashed currentColor;left:0;right:0;top:var(--probe-y)}
.datum{pointer-events:none;position:absolute;border:2px solid #d55e00;transform:translate(-50%,-50%);width:12px;height:12px;background:var(--paper)}
.datum::after{position:absolute;content:"A";top:-18px;left:-2px;font:bold 11px system-ui;color:var(--ink)}
.figures .zoom{border-radius:4px}
.figures .solo .plot,.figures .gallery .plot:only-child{height:max(370px,calc(100vh - 68px))}
@container(max-width:445px){.axis-tools .angles,.axis-tools button span{display:none}.axis-tools{padding-inline:6px}}
@container(max-width:320px){.axis-tools .factor,.figures header small{display:none}}
.stage .point-readout{position:absolute;pointer-events:none;top:7px;left:8px;max-width:calc(100% - 16px);font-size:11px;
 font-variant-numeric:tabular-nums;white-space:pre-wrap;overflow-wrap:anywhere;padding:4px 8px;background:var(--paper);border:1px solid var(--line);border-left:3px solid #d55e00}
.stage .probe{max-width:95%;white-space:pre-wrap;overflow-wrap:anywhere}
.axis-tools button:disabled{opacity:.42;cursor:default}
.axis-tools [data-action=restore]:enabled{color:var(--accent);background:var(--tint)}
div.units:not([hidden]),#compare-bar{display:flex;flex-wrap:wrap;align-items:center;gap:6px;padding:5px 12px;font-size:12px;background:var(--wash);border-bottom:1px solid var(--line)}
div.units input{width:5.5em;color:var(--ink);background:var(--paper);border:1px solid var(--line);padding:3px}
#compare-bar label{margin-left:auto;display:flex;align-items:center;gap:5px}
#compare-bar select{min-width:55px;width:auto}
#comparison{color:var(--muted);overflow-wrap:anywhere;min-width:0}
#comparison[data-ready=true]::before{content:"";display:inline-block;width:25px;border-top:2px dashed var(--accent);vertical-align:middle;margin-right:6px}
#samples .error-sample{font-weight:550;color:var(--accent);margin-left:8px}
#scope #wave{background:var(--paper);color:var(--ink)}
#scope.scope-dark #wave{color:#e2ecf4;background:#101820}
#statistics{width:100%;overflow:auto}
#statistics table{border-collapse:collapse;font-size:12px;text-align:right;width:100%;color:var(--ink)}
#statistics th,#statistics td{padding:6px 12px;white-space:nowrap;border-bottom:1px solid var(--line)}
#statistics th:first-child,#statistics td:first-child{text-align:left}
#statistics caption{padding:6px 12px;text-align:left;color:var(--muted)}
#statistics th{background:var(--wash)}
.models #simulate{background:#157248;color:white;border:1px solid #115e3a;border-radius:4px}
.models #simulate:disabled{opacity:.55}
.models :is(.sim-controls,.builder .bar){background:var(--wash);gap:7px;border-radius:3px}
#sheet .body{border-color:var(--muted);border-radius:2px;box-shadow:2px 2px var(--line);display:grid;grid-template-columns:30px minmax(0,1fr);grid-template-rows:1fr 1fr;gap:0 5px;padding:9px}
#sheet .body .glyph{width:30px;height:28px;grid-row:1/3;stroke:var(--accent);fill:none;stroke-width:1.75;pointer-events:none}
#sheet .body :is(strong,span){grid-column:2;text-align:left;justify-self:start}
#sheet .chosen .body{background:var(--tint);box-shadow:0 0 0 2px var(--accent)}
#sheet .pin{border-radius:2px;width:10px;height:10px;margin-top:-5px}
#sheet .out{right:-5px}
#sheet .in{left:-5px}
#wires .connected:not(:hover,:focus){color:var(--accent)}
#wires .connected .wire{stroke-width:2.5}
.models .builder .tile svg{border-radius:2px}

.figures .topbar{min-height:48px;height:auto;flex-wrap:wrap;padding-block:5px}
.figures .topbar .actions{max-width:100%;flex-wrap:wrap}
.camera-settings{display:flex;align-items:center;gap:6px 16px;flex-wrap:wrap;padding:6px 12px;border-bottom:1px solid var(--line);font-size:12px}
.camera-settings label{display:flex;gap:5px;align-items:center;flex:1}
.camera-settings input{min-width:60px;width:100%;accent-color:var(--accent)}
.camera-settings .degrees{min-width:35px;text-align:right}
#channel-ref{max-width:min(220px,48vw)}
#compare-bar label[hidden]{display:none}
#scope-info{display:flex;align-items:center;gap:6px 16px;flex-wrap:wrap;padding:5px 12px;color:var(--muted);font-size:12px}
#peak-reading{font-weight:600;color:var(--accent);overflow-wrap:anywhere}
#scope-csv{margin-left:auto;gap:6px}
#scope-csv svg{width:15px;height:15px}
#scope.residual #range::before{content:"Δ · calcul − référence  /  ";font-weight:600;color:var(--accent)}
#scope.residual #error-view{color:white;background:#096fa9;border-color:#096fa9}
#scope.residual #comparison::before{display:none}
#scope button:focus-visible,.figures button:focus-visible,.camera-settings input:focus-visible{outline:2px solid var(--accent);outline-offset:1px}
.units select{background:var(--vscode-dropdown-background,white);color:inherit;border:1px solid currentColor;padding:2px 6px}
@media(max-width:520px){.topbar button[data-action=linkY] span,.topbar button[data-action=linkAxes] span{display:none}.topbar .actions{gap:2px}}
.difference-panel{margin:12px 12px 0;padding:12px 16px;border:1px solid var(--line);border-left:3px solid var(--accent);border-radius:4px;background:var(--paper)}
.delta-controls,.trace-panel>div,#interval-panel>div:last-child{display:flex;align-items:center;gap:6px 12px;flex-wrap:wrap}
.delta-controls label{display:flex;align-items:center;min-width:0;gap:6px;font-weight:600}
.delta-controls :is(input,select),.trace-panel :is(input,select){min-width:0;max-width:min(235px,68vw);padding:4px 6px;border:1px solid var(--line);border-radius:3px;background:var(--paper);color:var(--ink)}
.delta-controls input{width:7em}
.delta-controls button,#interval-panel button{height:28px;padding:4px 10px;color:var(--accent);border:1px solid var(--line)}
.delta-controls button[aria-pressed=true]{color:white;background:#086caa}
.delta-layout{display:grid;grid-template-columns:auto minmax(0,1fr);align-items:center;gap:12px 20px;margin:12px 0}
.delta-map{position:relative;height:min(205px,31vw);max-width:320px}
.delta-map canvas{width:100%;height:100%;image-rendering:pixelated;display:block;cursor:crosshair}
.delta-map i{position:absolute;width:12px;height:12px;transform:translate(-50%,-50%);border-radius:50%;border:2px solid white;box-shadow:0 0 0 1.5px #18263d;pointer-events:none}
.delta-scale{height:8px;width:min(100%,240px);margin-top:7px;background:linear-gradient(90deg,#0f63ad,#f4f7f9,#bf3b27)}
.delta-limits,.delta-values small,.delta-alert,.trace-panel [role=status],.studio-trace small{font-size:12px;color:var(--muted)}
.delta-limits{width:min(100%,240px);display:flex;justify-content:space-between}
.delta-cell{padding:7px 10px;background:var(--wash);white-space:pre-line;overflow-wrap:anywhere;border-left:3px solid var(--green)}
.delta-stats,.delta-cell,.delta-alert{margin-top:7px}
@media(max-width:650px){.delta-layout{grid-template-columns:1fr}.difference-panel{margin-inline:6px;padding:8px}.delta-map{height:160px;max-width:100%;justify-self:center}}
.trace-panel{clear:both;border-block:1px solid var(--line);padding:7px 0}
.trace-panel summary{cursor:pointer;color:var(--accent);font-weight:600}
.trace-panel>div{padding:10px 0 3px}
.system:has(.trace-panel[open]) [data-node]{cursor:pointer}
.diagram [data-trace=off],#sheet [data-trace=off]{opacity:.34}
.diagram [data-trace=off]:is(:focus,:hover),#sheet [data-trace=off]:is(:focus-within,:hover){opacity:1}
.diagram [data-trace=start] rect{stroke:var(--purple);stroke-width:3;fill:var(--tint)}
.diagram path[data-trace=on],#wires [data-trace=on] .wire{stroke:var(--accent);stroke-width:3.2}
.diagram path[data-trace=on][data-physical]{stroke:var(--green)}
.diagram [data-trace=on] rect{stroke-width:2.4}
#sheet [data-trace=on] .body{border-color:var(--accent)}
.interval-scroll{overflow:auto}
#interval-panel{border-block:1px solid var(--line);background:var(--paper)}
.interval-options{font-size:12px}
.interval-options small{white-space:normal}
.interval-options :is(input,select){background:var(--paper);color:var(--ink);border:1px solid var(--line);padding:4px 6px;border-radius:4px}
.interval-options input{width:min(24ch,50vw);font-variant-numeric:tabular-nums}
.interval-options :is(input,select):focus-visible{outline:2px solid var(--accent);outline-offset:1px}
.interval-options input:invalid{border-color:var(--red,#cf4b39)}
#interval-rule{color:var(--muted)}
#interval-panel table{width:100%;border-collapse:collapse;font-size:12px;text-align:right}
#interval-panel :is(th,td,caption){padding:6px 12px;white-space:nowrap;border-bottom:1px solid var(--line)}
#interval-panel :is(th,td):first-child,#interval-panel caption{text-align:left}
#interval-panel th{background:var(--wash)}
#interval-panel>div:last-child{padding:6px 12px;justify-content:space-between}
`
