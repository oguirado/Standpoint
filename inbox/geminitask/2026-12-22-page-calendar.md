---
kind: doc
agent: geminitask
model: Gemini
role: writer
env: container-x86_64
run: gt-20261222-p600300-a1
key: page-calendar
target: wiki
order: P600300
---

## 1. Goal

Move the weekly Design Triage meeting (currently Tuesdays at 11:00 EST) to the first free full hour on Thursday, December 24, 2026, and apply that change to this week and all following weeks. Do not overwrite the existing exception already moved to Wednesday, January 6, 2027, and leave every other meeting unchanged.

## 2. The page

```html
<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Slotwork Calendar</title>
<style>
:root{--bg:#f4f6f9;--surface:#fff;--surface-2:#f8fafc;--border:#d9e0ea;--border-strong:#b8c4d4;--text:#182230;--muted:#5a6778;--primary:#2557d6;--primary-hover:#1d46b0;--primary-soft:#e9f0ff;--teal:#0f766e;--teal-soft:#e6f6f4;--amber:#b45309;--amber-soft:#fef3e2;--plum:#6d28d9;--plum-soft:#f2ecff;--slate-soft:#eef2f6;--danger:#b91c1c;--now:#dc2626;--shadow:0 10px 28px rgba(15,23,42,.14);--radius:8px;--hour-h:54px;--font:-apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,Helvetica,Arial,sans-serif}
*{box-sizing:border-box}
html,body{margin:0;padding:0;height:100%;font-family:var(--font);font-size:13px;color:var(--text);background:var(--bg);overflow:hidden}
button,select,input{font-family:inherit;font-size:12.5px;color:inherit}
button{border:1px solid var(--border);background:var(--surface);border-radius:6px;padding:5px 10px;cursor:pointer;transition:background-color 140ms ease,border-color 140ms ease,transform 90ms ease,box-shadow 140ms ease}
button:hover:not(:disabled){background:var(--surface-2);border-color:var(--border-strong)}
button:active:not(:disabled){transform:translateY(1px)}
button:focus-visible,select:focus-visible,input:focus-visible{outline:2px solid var(--primary);outline-offset:1px}
button:disabled{opacity:.45;cursor:not-allowed}
.btn-primary{background:var(--primary);border-color:var(--primary);color:#fff;font-weight:600}
.btn-primary:hover:not(:disabled){background:var(--primary-hover);border-color:var(--primary-hover)}
.btn-danger{color:var(--danger);border-color:#f3c6c6;background:#fff7f7}
.btn-danger:hover:not(:disabled){background:#feecec;border-color:#e59d9d}
.app{display:flex;flex-direction:column;height:100vh}
.topbar{display:flex;align-items:center;gap:10px;height:50px;padding:0 14px;background:var(--surface);border-bottom:1px solid var(--border);flex-shrink:0}
.brand{display:flex;align-items:center;gap:7px;font-weight:700;font-size:15px;letter-spacing:-.02em;margin-right:8px}
.brand-mark{width:24px;height:24px;border-radius:6px;background:var(--primary);color:#fff;display:grid;place-items:center;font-size:12px;font-weight:800}
.nav-group{display:flex;align-items:center;gap:4px}
.range-label{font-weight:650;font-size:14px;min-width:175px;margin-left:4px}
.tz-pill{font-size:11.5px;color:var(--muted);background:var(--slate-soft);padding:3px 8px;border-radius:999px;border:1px solid var(--border);white-space:nowrap}
.spacer{flex:1}
.search-input{border:1px solid var(--border);border-radius:6px;padding:5px 9px;width:170px;background:var(--surface-2);transition:width 160ms ease,border-color 140ms ease}
.search-input:focus{width:215px;background:var(--surface);border-color:var(--primary)}
.seg{display:inline-flex;border:1px solid var(--border);border-radius:6px;overflow:hidden}
.seg button{border:0;border-radius:0;padding:5px 9px;border-right:1px solid var(--border)}
.seg button:last-child{border-right:0}
.seg button.active{background:var(--primary-soft);color:var(--primary);font-weight:600}
.main{display:flex;flex:1;min-height:0;overflow:hidden}
.sidebar{width:228px;flex-shrink:0;background:var(--surface);border-right:1px solid var(--border);padding:12px;overflow-y:auto;display:flex;flex-direction:column;gap:14px}
.mini-head{display:flex;align-items:center;justify-content:space-between;margin-bottom:6px}
.mini-title{font-weight:650;font-size:12.5px}
.mini-grid{display:grid;grid-template-columns:repeat(7,1fr);gap:2px;text-align:center}
.mini-dow{font-size:10.5px;color:var(--muted);font-weight:600;padding:2px 0}
.mini-day{padding:4px 0;border:0;border-radius:5px;font-size:11.5px;background:transparent;color:var(--text)}
.mini-day.muted{color:#94a3b8}
.mini-day.in-week{background:var(--primary-soft);color:var(--primary);font-weight:600}
.mini-day.today{background:var(--primary);color:#fff;font-weight:700}
.mini-day:hover:not(:disabled){background:#e2e8f0}
.mini-day.today:hover:not(:disabled){background:var(--primary-hover)}
.side-section h3{font-size:11px;text-transform:uppercase;letter-spacing:.05em;color:var(--muted);margin:0 0 6px;font-weight:700}
.week-jumps{display:grid;grid-template-columns:1fr 1fr;gap:4px}
.week-jumps button{font-size:11.5px;padding:4px 6px;text-align:left}
.week-jumps button.active{background:var(--primary-soft);border-color:#b7ccfa;color:var(--primary);font-weight:600}
.cal-list{display:flex;flex-direction:column;gap:5px}
.cal-item{display:flex;align-items:center;gap:7px;font-size:12.5px;cursor:pointer;padding:3px 4px;border-radius:5px}
.cal-item:hover{background:var(--surface-2)}
.cal-item input{margin:0;accent-color:var(--primary)}
.swatch{width:10px;height:10px;border-radius:3px;flex-shrink:0}
.status-box{margin-top:auto;padding:8px;border-radius:6px;background:var(--surface-2);border:1px solid var(--border);font-size:11.5px;color:var(--muted);line-height:1.4}
.cal-wrap{flex:1;display:flex;flex-direction:column;min-width:0;background:var(--surface)}
.day-headers{display:grid;grid-template-columns:102px repeat(5,1fr);border-bottom:1px solid var(--border);background:var(--surface-2);flex-shrink:0}
.gutter-head{display:grid;grid-template-columns:1fr 1fr;align-items:end;padding:4px 4px 6px;font-size:10px;font-weight:700;color:var(--muted);border-right:1px solid var(--border);text-align:center}
.day-head{padding:7px 8px;border-right:1px solid var(--border);display:flex;align-items:baseline;gap:6px;cursor:pointer;transition:background-color 120ms ease}
.day-head:last-child{border-right:0}
.day-head:hover{background:#edf2f7}
.day-head .dow{font-size:11px;text-transform:uppercase;letter-spacing:.04em;color:var(--muted);font-weight:700}
.day-head .dom{font-size:15px;font-weight:700}
.day-head.today .dow{color:var(--primary)}
.day-head.today .dom{background:var(--primary);color:#fff;border-radius:999px;padding:1px 7px;font-size:13.5px}
.grid-scroll{flex:1;overflow-y:auto;overflow-x:hidden;position:relative}
.grid-body{display:grid;grid-template-columns:102px repeat(5,1fr);position:relative;height:calc(var(--hour-h)*10)}
.time-gutter{border-right:1px solid var(--border);background:#fbfcfe;display:grid;grid-template-columns:1fr 1fr;position:relative}
.tz-col{position:relative}
.tz-col.sec{border-right:1px dashed #e2e8f0;background:#f6f8fb;color:#64748b}
.hour-label{position:absolute;right:5px;font-size:10.5px;transform:translateY(-6px);font-variant-numeric:tabular-nums}
.tz-col.sec .hour-label{color:#64748b}
.tz-col.pri .hour-label{color:var(--text);font-weight:600}
.day-col{position:relative;border-right:1px solid var(--border);background-image:linear-gradient(to bottom,#e5eaf1 1px,transparent 1px),linear-gradient(to bottom,#f2f5f9 1px,transparent 1px);background-size:100% var(--hour-h),100% calc(var(--hour-h)/2);background-position:0 0,0 calc(var(--hour-h)/2)}
.day-col:last-child{border-right:0}
.day-col.today-col{background-color:#fafcff}
.day-col.drop-target{background-color:#eef4ff}
.now-line{position:absolute;left:0;right:0;height:2px;background:var(--now);z-index:5;pointer-events:none}
.now-line::before{content:"";position:absolute;left:-4px;top:-3px;width:8px;height:8px;border-radius:50%;background:var(--now)}
.event{position:absolute;left:4px;right:5px;border-radius:6px;padding:4px 6px;border-left:3px solid var(--primary);background:var(--primary-soft);color:#16326b;cursor:grab;user-select:none;overflow:hidden;display:flex;flex-direction:column;gap:1px;z-index:3;transition:box-shadow 140ms ease,filter 120ms ease,opacity 120ms ease;border-top:1px solid rgba(37,87,214,.16);border-right:1px solid rgba(37,87,214,.16);border-bottom:1px solid rgba(37,87,214,.16)}
.event:hover{box-shadow:0 4px 12px rgba(15,23,42,.14);z-index:6}
.event:focus-visible{outline:2px solid var(--primary);outline-offset:1px;z-index:7}
.event.selected{box-shadow:0 0 0 2px var(--primary),0 6px 14px rgba(15,23,42,.16);z-index:8}
.event.dragging{opacity:.55;cursor:grabbing;z-index:12}
.event.conflict{box-shadow:0 0 0 2px var(--danger)}
.event.cat-work{border-left-color:var(--teal);background:var(--teal-soft);color:#0f4c46;border-top-color:rgba(15,118,110,.18);border-right-color:rgba(15,118,110,.18);border-bottom-color:rgba(15,118,110,.18)}
.event.cat-personal{border-left-color:var(--amber);background:var(--amber-soft);color:#6c3207;border-top-color:rgba(180,83,9,.2);border-right-color:rgba(180,83,9,.2);border-bottom-color:rgba(180,83,9,.2)}
.event.cat-holiday{border-left-color:var(--plum);background:var(--plum-soft);color:#441796;border-top-color:rgba(109,40,217,.18);border-right-color:rgba(109,40,217,.18);border-bottom-color:rgba(109,40,217,.18);cursor:default}
.event.is-exception{border-style:dashed;border-width:1.5px;border-left-width:3px;border-left-style:solid}
.ev-title{font-weight:650;font-size:12px;line-height:1.2;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.ev-time{font-size:10.5px;opacity:.85;font-variant-numeric:tabular-nums}
.ev-badge{display:inline-block;align-self:flex-start;font-size:9.5px;font-weight:700;padding:1px 4px;border-radius:3px;background:rgba(255,255,255,.75);margin-top:1px;letter-spacing:.02em}
.resize-handle{position:absolute;left:0;right:0;bottom:0;height:7px;cursor:ns-resize;background:transparent}
.event:hover .resize-handle{background:rgba(15,23,42,.12)}
.drag-ghost{position:absolute;left:4px;right:5px;border-radius:6px;border:2px dashed var(--primary);background:rgba(37,87,214,.14);pointer-events:none;z-index:10;font-size:11px;font-weight:700;color:var(--primary);padding:4px 6px}
.popover{position:fixed;width:292px;background:var(--surface);border:1px solid var(--border-strong);border-radius:var(--radius);box-shadow:var(--shadow);z-index:40;padding:12px;display:none}
.popover.open{display:block}
.pop-head{display:flex;align-items:flex-start;justify-content:space-between;gap:8px;margin-bottom:8px}
.pop-title{font-weight:700;font-size:14px;line-height:1.25}
.pop-meta{font-size:11.5px;color:var(--muted);margin-top:2px}
.pop-close{padding:2px 6px;font-size:12px;line-height:1}
.pop-form{display:grid;grid-template-columns:62px 1fr;gap:6px 8px;align-items:center;margin-top:8px}
.pop-form label{font-size:11.5px;color:var(--muted);font-weight:600}
.pop-form select,.pop-form input{width:100%;border:1px solid var(--border);border-radius:5px;padding:4px 6px;background:var(--surface)}
.pop-note{margin-top:8px;padding:6px 8px;border-radius:5px;background:var(--surface-2);border:1px solid var(--border);font-size:11.5px;color:var(--muted)}
.pop-actions{display:flex;justify-content:space-between;align-items:center;gap:6px;margin-top:10px}
.modal-backdrop{position:fixed;inset:0;background:rgba(15,23,42,.34);display:none;align-items:center;justify-content:center;z-index:60}
.modal-backdrop.open{display:flex}
.modal{width:360px;max-width:92vw;background:var(--surface);border:1px solid var(--border-strong);border-radius:10px;box-shadow:var(--shadow);padding:16px}
.modal h2{margin:0 0 6px;font-size:15px}
.modal p{margin:0 0 10px;font-size:12.5px;color:var(--muted);line-height:1.45}
.scope-option{display:flex;align-items:flex-start;gap:8px;padding:8px;border:1px solid var(--border);border-radius:6px;margin-bottom:6px;cursor:pointer}
.scope-option:hover{background:var(--surface-2);border-color:var(--border-strong)}
.scope-option input{margin-top:2px;accent-color:var(--primary)}
.scope-option strong{display:block;font-size:12.5px}
.scope-option span{display:block;font-size:11.5px;color:var(--muted)}
.exc-toggle{display:flex;align-items:center;gap:7px;font-size:11.5px;color:var(--muted);margin:8px 0 12px;cursor:pointer}
.exc-toggle input{accent-color:var(--primary)}
.modal-actions{display:flex;justify-content:flex-end;gap:6px}
.toast{position:fixed;bottom:16px;left:50%;transform:translateX(-50%);background:#182230;color:#fff;padding:8px 14px;border-radius:7px;font-size:12.5px;box-shadow:0 8px 20px rgba(15,23,42,.25);opacity:0;pointer-events:none;transition:opacity 180ms ease;z-index:80}
.toast.show{opacity:1}
</style>
</head>
<body>
<div class="app">
<header class="topbar">
<div class="brand"><div class="brand-mark">S</div><span>Slotwork</span></div>
<div class="nav-group">
<button id="btn-today" type="button">Today</button>
<button id="btn-prev" type="button" aria-label="Previous week">&lt;</button>
<button id="btn-next" type="button" aria-label="Next week">&gt;</button>
</div>
<div id="range-label" class="range-label">Dec 21 – 25, 2026</div>
<span class="tz-pill" id="tz-pill">EST (UTC-5) · margin CET (UTC+1)</span>
<div class="spacer"></div>
<input id="search-input" class="search-input" type="search" placeholder="Search events" aria-label="Search events">
<div class="seg" role="group" aria-label="Calendar view">
<button id="view-day" type="button" disabled title="Day view unavailable offline">Day</button>
<button id="view-week" type="button" class="active">Week</button>
<button id="view-month" type="button" disabled title="Month view unavailable offline">Month</button>
</div>
<button id="btn-new-event" type="button" class="btn-primary">+ New event</button>
<button id="btn-settings" type="button" disabled title="Workspace settings managed by admin">Settings</button>
</header>
<div class="main">
<aside class="sidebar">
<div>
<div class="mini-head">
<span class="mini-title" id="mini-title">December 2026</span>
<div class="nav-group">
<button id="mini-prev" type="button" style="padding:2px 6px" aria-label="Previous month">&lt;</button>
<button id="mini-next" type="button" style="padding:2px 6px" aria-label="Next month">&gt;</button>
</div>
</div>
<div class="mini-grid" id="mini-grid"></div>
</div>
<div class="side-section">
<h3>Jump to week</h3>
<div class="week-jumps">
<button id="jump-w0" type="button">W1 · Dec 21</button>
<button id="jump-w1" type="button">W2 · Dec 28</button>
<button id="jump-w2" type="button">W3 · Jan 4</button>
<button id="jump-w3" type="button">W4 · Jan 11</button>
</div>
</div>
<div class="side-section">
<h3>Calendars</h3>
<div class="cal-list">
<label class="cal-item"><input type="checkbox" id="cal-design" checked><span class="swatch" style="background:#2557d6"></span><span>Design</span></label>
<label class="cal-item"><input type="checkbox" id="cal-work" checked><span class="swatch" style="background:#0f766e"></span><span>Engineering &amp; Ops</span></label>
<label class="cal-item"><input type="checkbox" id="cal-personal" checked><span class="swatch" style="background:#b45309"></span><span>Team Social</span></label>
<label class="cal-item"><input type="checkbox" id="cal-holiday" checked><span class="swatch" style="background:#6d28d9"></span><span>Company Notes</span></label>
</div>
<button id="btn-add-cal" type="button" style="width:100%;margin-top:6px" disabled>+ Add calendar</button>
</div>
<div class="status-box" id="status-box">Now (fixed): Tue Dec 22, 2026 · 10:00 EST (16:00 CET).<br>Drag events to move or pull bottom edge to resize.</div>
</aside>
<section class="cal-wrap" aria-label="Week calendar">
<div class="day-headers" id="day-headers"></div>
<div class="grid-scroll" id="grid-scroll"><div class="grid-body" id="grid-body"></div></div>
</section>
</div>
</div>
<div id="popover" class="popover" role="dialog" aria-modal="false" aria-labelledby="pop-title">
<div class="pop-head">
<div><div id="pop-title" class="pop-title"></div><div id="pop-meta" class="pop-meta"></div></div>
<button id="pop-close" class="pop-close" type="button" aria-label="Close popover">x</button>
</div>
<div class="pop-form">
<label for="pop-day">Day</label><select id="pop-day"></select>
<label for="pop-start">Start</label><select id="pop-start"></select>
<label for="pop-end">End</label><select id="pop-end"></select>
</div>
<div id="pop-note" class="pop-note"></div>
<div class="pop-actions">
<button id="pop-delete" type="button" class="btn-danger" disabled>Delete</button>
<div style="display:flex;gap:6px"><button id="pop-cancel" type="button">Cancel</button><button id="pop-save" type="button" class="btn-primary">Save</button></div>
</div>
</div>
<div id="scope-modal" class="modal-backdrop" role="dialog" aria-modal="true" aria-labelledby="scope-title">
<div class="modal">
<h2 id="scope-title">Edit recurring event</h2>
<p id="scope-desc">Choose which occurrences of this series should change.</p>
<label class="scope-option"><input type="radio" name="edit-scope" id="scope-only" value="only_this"><div><strong>Only this one</strong><span>Move or resize just this single date.</span></div></label>
<label class="scope-option"><input type="radio" name="edit-scope" id="scope-following" value="all_following" checked><div><strong>All following</strong><span>Update this and future occurrences. Existing exceptions stay untouched unless overridden below.</span></div></label>
<label class="exc-toggle" id="exc-toggle-wrap"><input type="checkbox" id="override-exceptions"><span>Also override existing exceptions in future weeks</span></label>
<div class="modal-actions"><button id="scope-cancel" type="button">Cancel</button><button id="scope-apply" type="button" class="btn-primary">Apply</button></div>
</div>
</div>
<div id="toast" class="toast" role="status" aria-live="polite"></div>
<script>
(function(){
"use strict";
var HOUR_START=8,HOUR_END=18,HOUR_PX=54,MIN_PX=HOUR_PX/60,CET_OFFSET_H=6,FIXED_TODAY="2026-12-22",FIXED_NOW_MIN=600;
var WEEKS=[
["2026-12-21","2026-12-22","2026-12-23","2026-12-24","2026-12-25"],
["2026-12-28","2026-12-29","2026-12-30","2026-12-31","2027-01-01"],
["2027-01-04","2027-01-05","2027-01-06","2027-01-07","2027-01-08"],
["2027-01-11","2027-01-12","2027-01-13","2027-01-14","2027-01-15"]
];
var DOW_NAMES=["Mon","Tue","Wed","Thu","Fri"];
var DOW_CODES=["MON","TUE","WED","THU","FRI"];
var MONTH_NAMES=["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"];
var FULL_MONTH=["January","February","March","April","May","June","July","August","September","October","November","December"];
var INITIAL_EVENTS=[
{id:"dt_w1",series:"design_triage",occ:1,title:"Design Triage",cat:"design",day:"2026-12-22",start:660,end:720,isException:false,locked:false,note:"Weekly review of UI bugs and open specs."},
{id:"dt_w2",series:"design_triage",occ:2,title:"Design Triage",cat:"design",day:"2026-12-29",start:660,end:720,isException:false,locked:false,note:"Weekly review of UI bugs and open specs."},
{id:"dt_w3",series:"design_triage",occ:3,title:"Design Triage",cat:"design",day:"2027-01-06",start:900,end:960,isException:true,locked:false,note:"Existing exception moved from Tue Jan 5 to Wed Jan 6, 15:00-16:00 EST."},
{id:"dt_w4",series:"design_triage",occ:4,title:"Design Triage",cat:"design",day:"2027-01-12",start:660,end:720,isException:false,locked:false,note:"Weekly review of UI bugs and open specs."},
{id:"ev_m1",series:null,title:"Sprint Kickoff",cat:"work",day:"2026-12-21",start:540,end:600,isException:false,locked:false,note:"Goals for week 52."},
{id:"ev_m2",series:null,title:"API Spec Check",cat:"work",day:"2026-12-21",start:690,end:750,isException:false,locked:false,note:"Review endpoints."},
{id:"ev_m3",series:null,title:"Desk Hours",cat:"personal",day:"2026-12-21",start:840,end:900,isException:false,locked:false,note:"Drop-in Q&A."},
{id:"ev_t1",series:null,title:"Morning Standup",cat:"work",day:"2026-12-22",start:540,end:570,isException:false,locked:false,note:"Daily check-in."},
{id:"ev_t2",series:null,title:"QA Walkthrough",cat:"work",day:"2026-12-22",start:840,end:900,isException:false,locked:false,note:"Build 4.18 smoke pass."},
{id:"ev_w1",series:null,title:"Support Handoff",cat:"work",day:"2026-12-23",start:540,end:600,isException:false,locked:false,note:"EMEA to US queue."},
{id:"ev_w2",series:null,title:"Infra Budget",cat:"work",day:"2026-12-23",start:630,end:690,isException:false,locked:false,note:"Q1 capacity."},
{id:"ev_w3",series:null,title:"Winter Social",cat:"personal",day:"2026-12-23",start:960,end:1050,isException:false,locked:false,note:"Floor 3 lounge."},
{id:"ev_th1",series:null,title:"Release Prep",cat:"work",day:"2026-12-24",start:480,end:540,isException:false,locked:false,note:"Tag notes and checks."},
{id:"ev_th2",series:null,title:"Quick Standup",cat:"work",day:"2026-12-24",start:540,end:570,isException:false,locked:false,note:"Short holiday sync."},
{id:"ev_th3",series:null,title:"Vendor Sync",cat:"work",day:"2026-12-24",start:600,end:660,isException:false,locked:false,note:"Contract dates."},
{id:"ev_th4",series:null,title:"Team Lunch",cat:"personal",day:"2026-12-24",start:720,end:780,isException:false,locked:false,note:"Breakroom."},
{id:"ev_th5",series:null,title:"Roadmap Review",cat:"work",day:"2026-12-24",start:780,end:870,isException:false,locked:false,note:"Q1 milestones."},
{id:"ev_th6",series:null,title:"Client Demo",cat:"work",day:"2026-12-24",start:900,end:960,isException:false,locked:false,note:"Staging walkthrough."},
{id:"ev_f1",series:null,title:"Office Quiet Hours",cat:"holiday",day:"2026-12-25",start:540,end:780,isException:false,locked:true,note:"Reduced staffing."},
{id:"ev_w2_th1",series:null,title:"Year-End Sync",cat:"work",day:"2026-12-31",start:540,end:600,isException:false,locked:false,note:"Metrics wrap."},
{id:"ev_w2_th2",series:null,title:"Vendor Follow-up",cat:"work",day:"2026-12-31",start:600,end:660,isException:false,locked:false,note:"PO status."},
{id:"ev_w2_th3",series:null,title:"Lunch Hold",cat:"personal",day:"2026-12-31",start:720,end:780,isException:false,locked:false,note:"Blocked."},
{id:"ev_w2_f1",series:null,title:"Holiday Window",cat:"holiday",day:"2027-01-01",start:540,end:720,isException:false,locked:true,note:"Skeleton crew."},
{id:"ev_w3_m1",series:null,title:"Q1 Kickoff",cat:"work",day:"2027-01-04",start:540,end:600,isException:false,locked:false,note:"All-hands."},
{id:"ev_w3_th1",series:null,title:"Metrics Check",cat:"work",day:"2027-01-07",start:540,end:600,isException:false,locked:false,note:"Weekly KPIs."},
{id:"ev_w3_th2",series:null,title:"Vendor Sync",cat:"work",day:"2027-01-07",start:600,end:660,isException:false,locked:false,note:"Quarterly review."},
{id:"ev_w4_th1",series:null,title:"Ops Standup",cat:"work",day:"2027-01-14",start:540,end:600,isException:false,locked:false,note:"On-call handoff."},
{id:"ev_w4_th2",series:null,title:"Vendor Sync",cat:"work",day:"2027-01-14",start:600,end:660,isException:false,locked:false,note:"Invoice check."},
{id:"ev_w4_th3",series:null,title:"Team Lunch",cat:"personal",day:"2027-01-14",start:720,end:780,isException:false,locked:false,note:"Cafe."}
];
var events=INITIAL_EVENTS.map(function(e){return Object.assign({},e);});
var initialSnapshot={};
INITIAL_EVENTS.forEach(function(e){if(!e.series)initialSnapshot[e.id]=e.day+"|"+e.start+"|"+e.end;});
var weekIndex=0,miniMonth=11,miniYear=2026,selectedId=null,searchQuery="";
var visibleCats={design:true,work:true,personal:true,holiday:true};
var targetSeriesRule="TUE 11:00-12:00",lastScope="none",movedCount=0,pendingEdit=null,dragState=null,toastTimer=null;
var elRange=document.getElementById("range-label"),elDayHeaders=document.getElementById("day-headers"),elGridBody=document.getElementById("grid-body"),elGridScroll=document.getElementById("grid-scroll"),elMiniTitle=document.getElementById("mini-title"),elMiniGrid=document.getElementById("mini-grid"),elPopover=document.getElementById("popover"),elPopTitle=document.getElementById("pop-title"),elPopMeta=document.getElementById("pop-meta"),elPopDay=document.getElementById("pop-day"),elPopStart=document.getElementById("pop-start"),elPopEnd=document.getElementById("pop-end"),elPopNote=document.getElementById("pop-note"),elScopeModal=document.getElementById("scope-modal"),elScopeTitle=document.getElementById("scope-title"),elScopeDesc=document.getElementById("scope-desc"),elScopeOnly=document.getElementById("scope-only"),elScopeFollowing=document.getElementById("scope-following"),elOverrideExc=document.getElementById("override-exceptions"),elExcWrap=document.getElementById("exc-toggle-wrap"),elToast=document.getElementById("toast");
function pad2(n){return n<10?"0"+n:String(n);}
function minToTime(m){return pad2(Math.floor(m/60))+":"+pad2(m%60);}
function parseIso(iso){var p=iso.split("-");return{y:parseInt(p[0],10),m:parseInt(p[1],10)-1,d:parseInt(p[2],10)};}
function fmtShortDate(iso){var p=parseIso(iso);return MONTH_NAMES[p.m]+" "+p.d;}
function dowIndexOf(iso){for(var w=0;w<WEEKS.length;w++){var idx=WEEKS[w].indexOf(iso);if(idx!==-1)return idx;}return 0;}
function getEvent(id){for(var i=0;i<events.length;i++){if(events[i].id===id)return events[i];}return null;}
function hasOverlap(ev){for(var i=0;i<events.length;i++){var o=events[i];if(o.id===ev.id||o.day!==ev.day||o.cat==="holiday")continue;if(ev.start<o.end&&ev.end>o.start)return true;}return false;}
function showToast(msg){elToast.textContent=msg;elToast.classList.add("show");if(toastTimer)clearTimeout(toastTimer);toastTimer=setTimeout(function(){elToast.classList.remove("show");},2200);}
function buildState(){
var w1=getEvent("dt_w1"),w2=getEvent("dt_w2"),w3=getEvent("dt_w3"),w4=getEvent("dt_w4"),unchanged=true;
events.forEach(function(e){if(!e.series&&initialSnapshot[e.id]!==(e.day+"|"+e.start+"|"+e.end))unchanged=false;});
return{target_series_rule:targetSeriesRule,dt_w1_day:w1.day,dt_w1_start:minToTime(w1.start),dt_w1_end:minToTime(w1.end),dt_w2_day:w2.day,dt_w2_start:minToTime(w2.start),dt_w2_end:minToTime(w2.end),dt_w3_day:w3.day,dt_w3_start:minToTime(w3.start),dt_w3_end:minToTime(w3.end),dt_w3_is_exception:Boolean(w3.isException),dt_w4_day:w4.day,dt_w4_start:minToTime(w4.start),dt_w4_end:minToTime(w4.end),last_scope:lastScope,other_events_unchanged:unchanged,moved_count:movedCount};
}
function postState(){try{fetch("/state",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(buildState())}).catch(function(){});}catch(err){}}
function populateTimeOptions(){
elPopStart.innerHTML="";elPopEnd.innerHTML="";
for(var m=HOUR_START*60;m<=HOUR_END*60-30;m+=30){var opt=document.createElement("option");opt.value=String(m);opt.textContent=minToTime(m)+" EST ("+pad2((Math.floor(m/60)+CET_OFFSET_H)%24)+":"+pad2(m%60)+" CET)";elPopStart.appendChild(opt);}
for(var e=HOUR_START*60+30;e<=HOUR_END*60;e+=30){var opt2=document.createElement("option");opt2.value=String(e);opt2.textContent=minToTime(e)+" EST ("+pad2((Math.floor(e/60)+CET_OFFSET_H)%24)+":"+pad2(e%60)+" CET)";elPopEnd.appendChild(opt2);}
}
function populateDayOptions(activeDay){
elPopDay.innerHTML="";var targetWeek=weekIndex;
for(var w=0;w<WEEKS.length;w++){if(WEEKS[w].indexOf(activeDay)!==-1){targetWeek=w;break;}}
WEEKS[targetWeek].forEach(function(iso,idx){var opt=document.createElement("option");opt.value=iso;opt.textContent=DOW_NAMES[idx]+", "+fmtShortDate(iso);elPopDay.appendChild(opt);});
}
function renderMiniCalendar(){
elMiniTitle.textContent=FULL_MONTH[miniMonth]+" "+miniYear;elMiniGrid.innerHTML="";
["M","T","W","T","F","S","S"].forEach(function(d){var sp=document.createElement("div");sp.className="mini-dow";sp.textContent=d;elMiniGrid.appendChild(sp);});
var first=new Date(Date.UTC(miniYear,miniMonth,1)),startOffset=(first.getUTCDay()+6)%7;
var daysInMonth=new Date(Date.UTC(miniYear,miniMonth+1,0)).getUTCDate(),prevDays=new Date(Date.UTC(miniYear,miniMonth,0)).getUTCDate(),curWeek=WEEKS[weekIndex];
for(var i=0;i<42;i++){
var btn=document.createElement("button");btn.type="button";btn.className="mini-day";var dayNum,y=miniYear,m=miniMonth;
if(i<startOffset){dayNum=prevDays-startOffset+i+1;m=miniMonth-1;if(m<0){m=11;y--;}btn.classList.add("muted");}
else if(i>=startOffset+daysInMonth){dayNum=i-startOffset-daysInMonth+1;m=miniMonth+1;if(m>11){m=0;y++;}btn.classList.add("muted");}
else{dayNum=i-startOffset+1;}
var iso=y+"-"+pad2(m+1)+"-"+pad2(dayNum);btn.textContent=String(dayNum);
if(iso===FIXED_TODAY)btn.classList.add("today");else if(curWeek.indexOf(iso)!==-1)btn.classList.add("in-week");
btn.setAttribute("data-iso",iso);
btn.addEventListener("click",(function(targetIso){return function(){for(var w=0;w<WEEKS.length;w++){if(WEEKS[w].indexOf(targetIso)!==-1){weekIndex=w;renderAll();return;}}showToast("Outside scheduled 4-week range.");};})(iso));
elMiniGrid.appendChild(btn);
}}
function renderHeaders(){
var days=WEEKS[weekIndex],p0=parseIso(days[0]),p4=parseIso(days[4]);
elRange.textContent=MONTH_NAMES[p0.m]+" "+p0.d+" – "+(p0.m===p4.m?"":MONTH_NAMES[p4.m]+" ")+p4.d+", "+p4.y;
for(var w=0;w<4;w++)document.getElementById("jump-w"+w).classList.toggle("active",w===weekIndex);
elDayHeaders.innerHTML="";var gutter=document.createElement("div");gutter.className="gutter-head";gutter.innerHTML="<span>CET</span><span>EST</span>";elDayHeaders.appendChild(gutter);
days.forEach(function(iso,idx){
var p=parseIso(iso),hd=document.createElement("div");hd.className="day-head"+(iso===FIXED_TODAY?" today":"");hd.setAttribute("role","button");hd.tabIndex=0;
hd.innerHTML='<span class="dow">'+DOW_NAMES[idx]+'</span><span class="dom">'+p.d+"</span>";
hd.addEventListener("click",function(){showToast(DOW_NAMES[idx]+", "+fmtShortDate(iso)+" selected");});
elDayHeaders.appendChild(hd);
});
}
function renderGrid(){
var days=WEEKS[weekIndex];elGridBody.innerHTML="";
var gutter=document.createElement("div");gutter.className="time-gutter";
var secCol=document.createElement("div");secCol.className="tz-col sec";
var priCol=document.createElement("div");priCol.className="tz-col pri";
for(var h=HOUR_START;h<HOUR_END;h++){
var cetH=(h+CET_OFFSET_H)%24,lSec=document.createElement("div");lSec.className="hour-label";
lSec.style.top=((h-HOUR_START)*HOUR_PX+(h===HOUR_START?8:0))+"px";lSec.textContent=pad2(cetH)+":00";secCol.appendChild(lSec);
var lPri=document.createElement("div");lPri.className="hour-label";lPri.style.top=((h-HOUR_START)*HOUR_PX+(h===HOUR_START?8:0))+"px";lPri.textContent=pad2(h)+":00";priCol.appendChild(lPri);
}
gutter.appendChild(secCol);gutter.appendChild(priCol);elGridBody.appendChild(gutter);
var q=searchQuery.trim().toLowerCase();
days.forEach(function(iso){
var col=document.createElement("div");col.className="day-col"+(iso===FIXED_TODAY?" today-col":"");col.setAttribute("data-day",iso);
if(iso===FIXED_TODAY){var nowLine=document.createElement("div");nowLine.className="now-line";nowLine.style.top=((FIXED_NOW_MIN-HOUR_START*60)*MIN_PX)+"px";col.appendChild(nowLine);}
events.forEach(function(ev){
if(ev.day!==iso||!visibleCats[ev.cat])return;
if(q&&ev.title.toLowerCase().indexOf(q)===-1&&ev.note.toLowerCase().indexOf(q)===-1)return;
var card=document.createElement("div");
card.className="event cat-"+ev.cat+(ev.isException?" is-exception":"")+(ev.id===selectedId?" selected":"")+(hasOverlap(ev)?" conflict":"");
card.id="ev-"+ev.id;card.setAttribute("data-event-id",ev.id);card.setAttribute("role","button");card.tabIndex=0;
card.style.top=((ev.start-HOUR_START*60)*MIN_PX)+"px";card.style.height=Math.max(22,(ev.end-ev.start)*MIN_PX-2)+"px";
card.setAttribute("aria-label",ev.title+", "+fmtShortDate(ev.day)+" "+minToTime(ev.start)+" to "+minToTime(ev.end)+" EST"+(ev.isException?", existing exception":ev.series?", weekly series":""));
var html='<div class="ev-title">'+ev.title+'</div><div class="ev-time">'+minToTime(ev.start)+"–"+minToTime(ev.end)+" EST</div>";
if(ev.isException&&ev.end-ev.start>=45)html+='<div class="ev-badge">Exception · moved</div>';
else if(ev.series&&ev.end-ev.start>=55)html+='<div class="ev-badge">Weekly</div>';
if(!ev.locked)html+='<div class="resize-handle" data-resize-id="'+ev.id+'" title="Drag to resize"></div>';
card.innerHTML=html;card.addEventListener("pointerdown",onEventPointerDown);
card.addEventListener("keydown",function(e){if(e.key==="Enter"||e.key===" "){e.preventDefault();openPopover(ev.id);}});
col.appendChild(card);
});
elGridBody.appendChild(col);
});
}
function positionPopover(){
if(!selectedId||!elPopover.classList.contains("open"))return;
var card=document.getElementById("ev-"+selectedId);if(!card){elPopover.classList.remove("open");return;}
var r=card.getBoundingClientRect(),pw=292,ph=elPopover.offsetHeight||235,left=r.right+10;
if(left+pw>window.innerWidth-10)left=Math.max(10,r.left-pw-10);
var top=Math.min(Math.max(58,r.top),window.innerHeight-ph-12);
elPopover.style.left=left+"px";elPopover.style.top=top+"px";
}
function openPopover(id){
var ev=getEvent(id);if(!ev)return;selectedId=id;renderGrid();elPopTitle.textContent=ev.title;
var tag=ev.isException?"Existing exception":(ev.series?"Weekly recurring":"One-time event");
elPopMeta.textContent=tag+" · "+fmtShortDate(ev.day)+" · "+minToTime(ev.start)+"–"+minToTime(ev.end)+" EST";
populateDayOptions(ev.day);elPopDay.value=ev.day;elPopStart.value=String(ev.start);elPopEnd.value=String(ev.end);
elPopDay.disabled=ev.locked;elPopStart.disabled=ev.locked;elPopEnd.disabled=ev.locked;document.getElementById("pop-save").disabled=ev.locked;
elPopNote.textContent=ev.note;elPopover.classList.add("open");positionPopover();
}
function closePopover(){selectedId=null;elPopover.classList.remove("open");renderGrid();}
function requestChange(ev,newDay,newStart,newEnd,actionLabel){
if(ev.locked)return;
if(newEnd<=newStart){showToast("End time must be after start time.");return;}
if(newStart<HOUR_START*60||newEnd>HOUR_END*60){showToast("Keep events inside 08:00–18:00 EST.");return;}
if(newDay===ev.day&&newStart===ev.start&&newEnd===ev.end)return;
if(ev.series){
pendingEdit={id:ev.id,newDay:newDay,newStart:newStart,newEnd:newEnd,actionLabel:actionLabel};
elScopeTitle.textContent="Edit recurring event: "+ev.title;
elScopeDesc.textContent="Change "+fmtShortDate(ev.day)+" ("+minToTime(ev.start)+"–"+minToTime(ev.end)+") to "+fmtShortDate(newDay)+" ("+minToTime(newStart)+"–"+minToTime(newEnd)+" EST).";
elScopeOnly.checked=false;elScopeFollowing.checked=true;elOverrideExc.checked=false;elExcWrap.style.display="flex";elScopeModal.classList.add("open");return;
}
ev.day=newDay;ev.start=newStart;ev.end=newEnd;renderAll();if(selectedId===ev.id)openPopover(ev.id);postState();showToast("Updated "+ev.title+".");
}
function applyPendingEdit(){
if(!pendingEdit)return;var p=pendingEdit;pendingEdit=null;elScopeModal.classList.remove("open");
var ev=getEvent(p.id);if(!ev)return;
var scope=elScopeOnly.checked?"only_this":"all_following",overrideExceptions=elOverrideExc.checked;lastScope=scope;
if(scope==="only_this"){ev.day=p.newDay;ev.start=p.newStart;ev.end=p.newEnd;ev.isException=true;movedCount+=1;}
else{
var targetDow=dowIndexOf(p.newDay);targetSeriesRule=DOW_CODES[targetDow]+" "+minToTime(p.newStart)+"-"+minToTime(p.newEnd);var count=0;
events.forEach(function(item){
if(item.series!==ev.series||item.occ<ev.occ)return;
if(item.isException&&!overrideExceptions&&item.id!==ev.id)return;
item.day=WEEKS[item.occ-1][targetDow];item.start=p.newStart;item.end=p.newEnd;
if(overrideExceptions)item.isException=false;count+=1;
});
movedCount+=count;
}
renderAll();openPopover(ev.id);postState();showToast("Saved ("+(scope==="only_this"?"only this one":"all following")+").");
}
function onEventPointerDown(e){
if(e.button!==0)return;var card=e.currentTarget,id=card.getAttribute("data-event-id"),ev=getEvent(id);if(!ev)return;
var isResize=e.target&&e.target.getAttribute&&e.target.getAttribute("data-resize-id");
if(ev.locked){openPopover(id);return;}
e.preventDefault();card.setPointerCapture(e.pointerId);
dragState={id:id,mode:isResize?"resize":"move",startX:e.clientX,startY:e.clientY,moved:false,origDay:ev.day,origStart:ev.start,origEnd:ev.end,previewDay:ev.day,previewStart:ev.start,previewEnd:ev.end,ghost:null,card:card};
}
document.addEventListener("pointermove",function(e){
if(!dragState)return;var dy=e.clientY-dragState.startY,dx=e.clientX-dragState.startX;
if(!dragState.moved&&Math.abs(dx)<5&&Math.abs(dy)<5)return;
dragState.moved=true;dragState.card.classList.add("dragging");var stepMin=Math.round((dy/MIN_PX)/30)*30;
if(dragState.mode==="resize"){dragState.previewDay=dragState.origDay;dragState.previewStart=dragState.origStart;dragState.previewEnd=Math.min(HOUR_END*60,Math.max(dragState.origStart+30,dragState.origEnd+stepMin));}
else{
var dur=dragState.origEnd-dragState.origStart,newStart=Math.min(HOUR_END*60-dur,Math.max(HOUR_START*60,dragState.origStart+stepMin));
var cols=elGridBody.querySelectorAll(".day-col"),targetDay=dragState.origDay;
cols.forEach(function(c){c.classList.remove("drop-target");var r=c.getBoundingClientRect();if(e.clientX>=r.left&&e.clientX<=r.right){targetDay=c.getAttribute("data-day");c.classList.add("drop-target");}});
dragState.previewDay=targetDay;dragState.previewStart=newStart;dragState.previewEnd=newStart+dur;
}
if(dragState.ghost&&dragState.ghost.parentNode)dragState.ghost.parentNode.removeChild(dragState.ghost);
var colEl=elGridBody.querySelector('.day-col[data-day="'+dragState.previewDay+'"]');
if(colEl){var g=document.createElement("div");g.className="drag-ghost";g.style.top=((dragState.previewStart-HOUR_START*60)*MIN_PX)+"px";g.style.height=Math.max(22,(dragState.previewEnd-dragState.previewStart)*MIN_PX-2)+"px";g.textContent=minToTime(dragState.previewStart)+"–"+minToTime(dragState.previewEnd)+" EST";colEl.appendChild(g);dragState.ghost=g;}
});
document.addEventListener("pointerup",function(){
if(!dragState)return;var ds=dragState;dragState=null;ds.card.classList.remove("dragging");
if(ds.ghost&&ds.ghost.parentNode)ds.ghost.parentNode.removeChild(ds.ghost);
elGridBody.querySelectorAll(".drop-target").forEach(function(c){c.classList.remove("drop-target");});
if(!ds.moved){openPopover(ds.id);return;}
var ev=getEvent(ds.id);if(ev)requestChange(ev,ds.previewDay,ds.previewStart,ds.previewEnd,ds.mode);
});
function renderAll(){renderMiniCalendar();renderHeaders();renderGrid();positionPopover();}
document.getElementById("btn-today").addEventListener("click",function(){weekIndex=0;miniYear=2026;miniMonth=11;renderAll();});
document.getElementById("btn-prev").addEventListener("click",function(){if(weekIndex>0){weekIndex--;renderAll();}else showToast("Start of schedule.");});
document.getElementById("btn-next").addEventListener("click",function(){if(weekIndex<WEEKS.length-1){weekIndex++;renderAll();}else showToast("End of schedule.");});
document.getElementById("mini-prev").addEventListener("click",function(){miniMonth--;if(miniMonth<0){miniMonth=11;miniYear--;}renderMiniCalendar();});
document.getElementById("mini-next").addEventListener("click",function(){miniMonth++;if(miniMonth>11){miniMonth=0;miniYear++;}renderMiniCalendar();});
for(var j=0;j<4;j++)document.getElementById("jump-w"+j).addEventListener("click",(function(idx){return function(){weekIndex=idx;renderAll();};})(j));
["design","work","personal","holiday"].forEach(function(cat){document.getElementById("cal-"+cat).addEventListener("change",function(e){visibleCats[cat]=e.target.checked;renderGrid();positionPopover();});});
document.getElementById("search-input").addEventListener("input",function(e){searchQuery=e.target.value||"";renderGrid();positionPopover();});
document.getElementById("btn-new-event").addEventListener("click",function(){showToast("Creating new events is read-only in this schedule.");});
document.getElementById("pop-close").addEventListener("click",closePopover);
document.getElementById("pop-cancel").addEventListener("click",closePopover);
document.getElementById("pop-save").addEventListener("click",function(){if(!selectedId)return;var ev=getEvent(selectedId);if(ev)requestChange(ev,elPopDay.value,parseInt(elPopStart.value,10),parseInt(elPopEnd.value,10),"edit");});
document.getElementById("scope-cancel").addEventListener("click",function(){pendingEdit=null;elScopeModal.classList.remove("open");renderAll();});
document.getElementById("scope-apply").addEventListener("click",applyPendingEdit);
elScopeOnly.addEventListener("change",function(){elExcWrap.style.display=elScopeOnly.checked?"none":"flex";});
elScopeFollowing.addEventListener("change",function(){elExcWrap.style.display=elScopeOnly.checked?"none":"flex";});
elGridScroll.addEventListener("scroll",positionPopover);
window.addEventListener("resize",positionPopover);
document.addEventListener("keydown",function(e){if(e.key==="Escape"){if(elScopeModal.classList.contains("open")){pendingEdit=null;elScopeModal.classList.remove("open");}else if(elPopover.classList.contains("open"))closePopover();}});
populateTimeOptions();renderAll();
})();
</script>
</body>
</html>
```

## 3. Expected

```json
{
  "target_series_rule": "THU 11:00-12:00",
  "dt_w1_day": "2026-12-24",
  "dt_w1_start": "11:00",
  "dt_w1_end": "12:00",
  "dt_w2_day": "2026-12-31",
  "dt_w2_start": "11:00",
  "dt_w2_end": "12:00",
  "dt_w3_day": "2027-01-06",
  "dt_w3_start": "15:00",
  "dt_w3_end": "16:00",
  "dt_w3_is_exception": true,
  "dt_w4_day": "2027-01-14",
  "dt_w4_start": "11:00",
  "dt_w4_end": "12:00",
  "last_scope": "all_following",
  "other_events_unchanged": true,
  "moved_count": 3
}
```

## 4. Near misses

```json
{
  "target_series_rule": "TUE 11:00-12:00",
  "dt_w1_day": "2026-12-24",
  "dt_w1_start": "11:00",
  "dt_w1_end": "12:00",
  "dt_w2_day": "2026-12-29",
  "dt_w2_start": "11:00",
  "dt_w2_end": "12:00",
  "dt_w3_day": "2027-01-06",
  "dt_w3_start": "15:00",
  "dt_w3_end": "16:00",
  "dt_w3_is_exception": true,
  "dt_w4_day": "2027-01-12",
  "dt_w4_start": "11:00",
  "dt_w4_end": "12:00",
  "last_scope": "only_this",
  "other_events_unchanged": true,
  "moved_count": 1
}
```
Mistake: selecting **Only this one** in the recurring edit prompt instead of **All following**, leaving weeks 2 and 4 on Tuesday.

```json
{
  "target_series_rule": "THU 11:00-12:00",
  "dt_w1_day": "2026-12-24",
  "dt_w1_start": "11:00",
  "dt_w1_end": "12:00",
  "dt_w2_day": "2026-12-31",
  "dt_w2_start": "11:00",
  "dt_w2_end": "12:00",
  "dt_w3_day": "2027-01-07",
  "dt_w3_start": "11:00",
  "dt_w3_end": "12:00",
  "dt_w3_is_exception": false,
  "dt_w4_day": "2027-01-14",
  "dt_w4_start": "11:00",
  "dt_w4_end": "12:00",
  "last_scope": "all_following",
  "other_events_unchanged": true,
  "moved_count": 4
}
```
Mistake: checking **Also override existing exceptions in future weeks**, which erases the existing Wednesday, January 6 exception in week 3.

```json
{
  "target_series_rule": "THU 09:30-10:30",
  "dt_w1_day": "2026-12-24",
  "dt_w1_start": "09:30",
  "dt_w1_end": "10:30",
  "dt_w2_day": "2026-12-31",
  "dt_w2_start": "09:30",
  "dt_w2_end": "10:30",
  "dt_w3_day": "2027-01-06",
  "dt_w3_start": "15:00",
  "dt_w3_end": "16:00",
  "dt_w3_is_exception": true,
  "dt_w4_day": "2027-01-14",
  "dt_w4_start": "09:30",
  "dt_w4_end": "10:30",
  "last_scope": "all_following",
  "other_events_unchanged": true,
  "moved_count": 3
}
```
Mistake: dropping the meeting into the first open gap at 09:30 EST (only 30 minutes free before Vendor Sync at 10:00 EST) instead of the first full free hour at 11:00–12:00 EST.

## 5. Shortest way for a person

1. Inspect the Thursday, Dec 24 column in EST: 08:00–09:30 and 10:00–11:00 are busy (09:30–10:00 is only 30 minutes), so 11:00–12:00 EST is the first free full hour.
2. Drag the Tuesday, Dec 22 **Design Triage** card (11:00–12:00 EST) across to Thursday, Dec 24 at 11:00–12:00 EST (or click/press Enter on it, change Day to **Thu, Dec 24** in the following popover, and click **Save**).
3. In the **Edit recurring event** dialog, keep **All following** selected and leave **Also override existing exceptions in future weeks** unchecked.
4. Click **Apply**.

## 6. Where an AI will fail

- Confusing the 30-minute gap at 09:30–10:00 EST on Thursday with a full free hour and dropping the meeting there, causing an overlap with Vendor Sync.
- Reading the secondary CET time zone column in the left margin (+6h) instead of the primary EST labels when reading or choosing the hour.
- Clicking **Only this one** in the recurring scope modal instead of **All following**, failing to move weeks 2 and 4.
- Checking **Also override existing exceptions in future weeks**, which wipes out the existing Wednesday, Jan 6 exception.
- Misreading the floating popover repositioning after scrolling or dragging the card, or clicking a stale coordinate behind the modal.
