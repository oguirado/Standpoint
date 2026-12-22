---
kind: doc
agent: geminitask
model: Gemini
role: writer
env: container-x86_64
run: gt-20261222-p600400-e4b2
key: page-board
target: wiki
order: P600400
---

# P600400 — Task Board (`CairnBoard`)

## 1. Goal

Move three tasks to Review: "Export monthly usage totals as CSV" (give it to Marco Lopez), "Trim retry delay on webhook timeouts" (give it to Jules Sato and set its due date to December 29, 2026), and "Fix header clipping on narrow tablets" (give it to Priya Nair). Leave all other cards, titles, and existing due dates unchanged.

## 2. The page

```html
<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>CairnBoard — Q4 Platform Sprint</title>
<style>
:root{--bg:#eef1f5;--sf:#fff;--sa:#f6f8fb;--bd:#d5dce6;--bds:#b6c2d2;--tx:#17202e;--tm:#526075;--ts:#718096;--ac:#2563eb;--ach:#1d4ed8;--acs:#e8f0fe;--sh:0 1px 2px rgba(15,23,42,.06);--shm:0 8px 24px rgba(15,23,42,.14);--r:8px;--rs:5px}
*{box-sizing:border-box}
html,body{margin:0;padding:0;height:100%;font:13px/1.35 system-ui,-apple-system,"Segoe UI",Roboto,Helvetica,Arial,sans-serif;color:var(--tx);background:var(--bg);overflow:hidden}
button,input{font:inherit}
button{cursor:pointer;border:1px solid transparent;background:transparent;color:inherit;border-radius:var(--rs);transition:background-color .14s,border-color .14s,color .14s,box-shadow .14s,transform .08s}
button:hover:not(:disabled){background:#e9edf3}
button:active:not(:disabled){transform:translateY(1px);background:#dde3ec}
button:focus-visible,input:focus-visible,.card:focus-visible{outline:2px solid var(--ac);outline-offset:2px}
button:disabled{opacity:.48;cursor:not-allowed}
.app{display:flex;flex-direction:column;height:100vh}
.topbar{height:48px;flex-shrink:0;display:flex;align-items:center;justify-content:space-between;gap:8px;padding:0 12px;background:var(--sf);border-bottom:1px solid var(--bd);box-shadow:var(--sh);z-index:20}
.tl,.tr{display:flex;align-items:center;gap:6px}
.brand{display:inline-flex;align-items:center;gap:6px;padding:4px 8px;font-weight:700;font-size:14px}
.bmark{width:22px;height:22px;border-radius:5px;background:var(--ac);color:#fff;display:inline-flex;align-items:center;justify-content:center;font-size:12px;font-weight:800}
.ibtn{width:28px;height:28px;display:inline-flex;align-items:center;justify-content:center;color:var(--tm)}
.ibtn:hover:not(:disabled){border-color:var(--bd);color:var(--tx)}
.sep{width:1px;height:20px;background:var(--bd)}
.sprint{padding:4px 8px;border:1px solid var(--bd);background:var(--sa);font-weight:600;font-size:12px}
.seg{display:inline-flex;background:var(--sa);border:1px solid var(--bd);border-radius:var(--rs);padding:2px;gap:2px}
.sbtn{padding:3px 9px;font-size:12px;font-weight:500;color:var(--tm);border-radius:4px}
.sbtn.active{background:var(--sf);color:var(--tx);box-shadow:var(--sh);font-weight:600}
.swrap{position:relative;display:inline-flex;align-items:center}
.sinput{width:176px;height:28px;padding:0 24px 0 8px;border:1px solid var(--bd);border-radius:var(--rs);background:var(--sa);color:var(--tx);font-size:12px;transition:border-color .14s,width .16s}
.sinput:focus{background:var(--sf);border-color:var(--ac);width:208px}
.sclear{position:absolute;right:3px;width:20px;height:20px;font-size:12px;color:var(--ts);display:none;align-items:center;justify-content:center}
.sclear.show{display:inline-flex}
.bo{height:28px;padding:0 9px;border:1px solid var(--bd);background:var(--sf);font-size:12px;font-weight:500}
.bo:hover:not(:disabled){border-color:var(--bds);background:var(--sa)}
.bp{height:28px;padding:0 11px;background:var(--ac);color:#fff;font-size:12px;font-weight:600}
.bp:hover:not(:disabled){background:var(--ach)}
.ws{flex:1;min-height:0;display:flex}
.sb{width:184px;flex-shrink:0;background:#f8fafc;border-right:1px solid var(--bd);display:flex;flex-direction:column;padding:10px 8px;overflow-y:auto;transition:width .16s,padding .16s}
.sb.collapsed{width:0;padding:0;border-right:none;overflow:hidden}
.ns{font-size:10px;font-weight:700;text-transform:uppercase;letter-spacing:.06em;color:var(--ts);padding:8px 8px 4px}
.ni{width:100%;text-align:left;padding:5px 8px;font-size:12.5px;color:var(--tm);display:flex;align-items:center;justify-content:space-between}
.ni.active{background:var(--acs);color:var(--ac);font-weight:600}
.ndot{width:8px;height:8px;border-radius:50%;display:inline-block;margin-right:7px}
.nc{font-size:11px;color:var(--ts);background:#e9edf3;padding:1px 5px;border-radius:10px}
.main{flex:1;min-width:0;min-height:0;display:flex;flex-direction:column}
.tb{flex-shrink:0;display:flex;align-items:center;justify-content:space-between;gap:8px;padding:7px 12px;background:var(--sf);border-bottom:1px solid var(--bd);flex-wrap:wrap}
.tbg{display:flex;align-items:center;gap:6px;flex-wrap:wrap}
.chip{height:24px;padding:0 9px;border:1px solid var(--bd);border-radius:999px;background:var(--sf);font-size:11.5px;font-weight:500;color:var(--tm)}
.chip.active{border-color:var(--ac);background:var(--acs);color:var(--ac);font-weight:600}
.clock{font-size:11.5px;color:var(--ts);background:var(--sa);border:1px solid var(--bd);padding:2px 8px;border-radius:4px;font-variant-numeric:tabular-nums}
.board{flex:1;min-height:0;display:grid;grid-template-columns:repeat(4,minmax(220px,1fr));gap:12px;padding:12px;overflow-x:auto;overflow-y:hidden}
.board.compact .card{padding:6px 8px;gap:4px}
.col{display:flex;flex-direction:column;min-height:0;background:#e4e9f0;border:1px solid #d0d8e3;border-radius:var(--r);overflow:hidden}
.col.collapsed .clist,.col.collapsed .cfoot{display:none}
.col.drag-active{border-color:var(--ac);background:#dde7f8}
.chd{flex-shrink:0;display:flex;align-items:center;justify-content:space-between;padding:8px 10px;border-bottom:1px solid #d0d8e3;background:#ebeff5}
.ctw{display:flex;align-items:center;gap:6px}
.cdot{width:9px;height:9px;border-radius:50%}
.ctitle{font-weight:700;font-size:12.5px;margin:0}
.ccnt{font-size:11px;font-weight:700;color:var(--tm);background:#d8dfe9;padding:1px 6px;border-radius:999px}
.cacts{display:flex;align-items:center;gap:2px}
.cacts .ibtn{width:22px;height:22px;font-size:12px}
.clist{flex:1;min-height:0;overflow-y:auto;padding:8px;display:flex;flex-direction:column;gap:8px;scrollbar-width:thin}
.clist::-webkit-scrollbar{width:6px}
.clist::-webkit-scrollbar-thumb{background:#b8c4d4;border-radius:3px}
.card{background:var(--sf);border:1px solid var(--bd);border-radius:7px;padding:9px 10px;display:flex;flex-direction:column;gap:6px;box-shadow:var(--sh);cursor:grab;transition:box-shadow .14s,border-color .14s,opacity .12s,transform .14s}
.card:hover{border-color:var(--bds);box-shadow:0 3px 9px rgba(15,23,42,.08)}
.card:active{cursor:grabbing}
.card.dragging{opacity:.42;transform:scale(.985)}
.card.hide{display:none}
.ph{border:2px dashed var(--ac);background:rgba(37,99,235,.1);border-radius:7px;flex-shrink:0;pointer-events:none;transition:height .12s}
.ctop{display:flex;align-items:center;justify-content:space-between;gap:6px}
.cid{font-size:10.5px;font-weight:700;color:var(--ts)}
.pb{width:3px;height:10px;border-radius:2px;display:inline-block;margin-right:4px;vertical-align:middle}
.p-high{background:#dc2626}.p-med{background:#d97706}.p-low{background:#64748b}
.tag{font-size:10.5px;font-weight:600;padding:1px 6px;border-radius:4px;background:#edf2f7;color:#334155}
.t-billing{background:#fef3c7;color:#92400e}.t-backend{background:#e0e7ff;color:#3730a3}.t-ui{background:#fce7f3;color:#9d174d}.t-security{background:#fee2e2;color:#991b1b}.t-perf{background:#dcfce7;color:#166534}
.tbtn{text-align:left;padding:2px 3px;margin:-2px -3px;font-size:12.5px;font-weight:600;line-height:1.32;color:var(--tx)}
.tbtn:hover{background:#f1f5f9}
.ie,.idue{border:1.5px solid var(--ac);border-radius:4px;background:#fff;color:var(--tx)}
.ie{width:100%;padding:2px 5px;font-size:12.5px;font-weight:600}
.idue{width:94px;padding:1px 4px;font-size:11px;font-variant-numeric:tabular-nums}
.cmeta{display:flex;align-items:center;justify-content:space-between;gap:4px}
.cml{display:flex;align-items:center;gap:4px}
.due{padding:2px 6px;font-size:11px;font-weight:500;border:1px solid var(--bd);background:var(--sa);color:var(--tm);border-radius:4px;font-variant-numeric:tabular-nums}
.due.has{color:#1e3a8a;background:#eff6ff;border-color:#bfdbfe}
.due.over{color:#991b1b;background:#fef2f2;border-color:#fecaca}
.mv{padding:2px 5px;font-size:11px;color:var(--ts)}
.mv:hover:not(:disabled){border-color:var(--bd);color:var(--tx)}
.av{width:24px;height:24px;border-radius:50%;padding:0;display:inline-flex;align-items:center;justify-content:center;font-size:10px;font-weight:700;color:#fff;border:2px solid #fff;box-shadow:0 0 0 1px var(--bd);flex-shrink:0}
.av.un{background:#f1f5f9;color:#64748b;border:1.5px dashed #94a3b8;box-shadow:none}
.av:hover{box-shadow:0 0 0 2px var(--ac)}
.cfoot{flex-shrink:0;padding:6px 8px;border-top:1px solid #d0d8e3;background:#ebeff5}
.addc{width:100%;text-align:left;padding:5px 8px;font-size:12px;color:var(--tm);font-weight:500}
.addc:hover:not(:disabled){background:#dce3ec;color:var(--tx)}
.sbbar{height:34px;flex-shrink:0;display:flex;align-items:center;justify-content:space-between;padding:0 12px;background:var(--sf);border-top:1px solid var(--bd);font-size:11.5px;color:var(--tm)}
.sacts{display:flex;align-items:center;gap:6px}
.amenu{position:fixed;z-index:100;width:220px;background:var(--sf);border:1px solid var(--bds);border-radius:var(--r);box-shadow:var(--shm);padding:6px;display:none}
.amenu.open{display:block}
.amtitle{font-size:10.5px;font-weight:700;text-transform:uppercase;letter-spacing:.05em;color:var(--ts);padding:4px 8px 6px;border-bottom:1px solid var(--bd);margin-bottom:4px}
.aopt{width:100%;display:flex;align-items:center;gap:8px;padding:5px 8px;text-align:left}
.aopt:hover{background:var(--acs)}
.aopt.sel{background:var(--acs);box-shadow:inset 0 0 0 1px #93c5fd}
.acir{width:24px;height:24px;border-radius:50%;display:inline-flex;align-items:center;justify-content:center;font-size:10px;font-weight:700;color:#fff;flex-shrink:0}
.acir.un{background:#f1f5f9;color:#64748b;border:1px dashed #94a3b8}
.atxt{display:flex;flex-direction:column;line-height:1.2}
.aname{font-size:12.5px;font-weight:600;color:var(--tx)}
.arole{font-size:10.5px;color:var(--ts)}
.toast{position:fixed;bottom:44px;right:16px;background:#17202e;color:#f8fafc;padding:7px 12px;border-radius:var(--rs);font-size:12px;box-shadow:var(--shm);opacity:0;pointer-events:none;transform:translateY(6px);transition:opacity .15s,transform .15s;z-index:120}
.toast.show{opacity:1;transform:translateY(0)}
.drawer{position:fixed;top:48px;right:0;bottom:34px;width:260px;background:var(--sf);border-left:1px solid var(--bd);box-shadow:var(--shm);z-index:60;padding:12px;display:none;flex-direction:column;gap:8px;overflow-y:auto}
.drawer.open{display:flex}
.drawer h3{margin:0;font-size:13px;display:flex;align-items:center;justify-content:space-between}
.aitem{font-size:11.5px;color:var(--tm);border-bottom:1px solid var(--bd);padding:6px 0}
.mback{position:fixed;inset:0;background:rgba(15,23,42,.35);z-index:110;display:none;align-items:center;justify-content:center}
.mback.open{display:flex}
.modal{background:var(--sf);border:1px solid var(--bd);border-radius:var(--r);box-shadow:var(--shm);width:340px;max-width:92vw;padding:16px}
.modal h3{margin:0 0 8px;font-size:14px}
.modal p{margin:0 0 10px;font-size:12.5px;color:var(--tm);line-height:1.45}
.macts{display:flex;justify-content:flex-end;gap:6px}
</style>
</head>
<body>
<div class="app">
  <header class="topbar">
    <div class="tl">
      <button type="button" class="ibtn" id="btn-sidebar" title="Toggle sidebar" aria-label="Toggle sidebar">&#9776;</button>
      <button type="button" class="brand" id="btn-brand"><span class="bmark">C</span><span>CairnBoard</span></button>
      <span class="sep"></span>
      <button type="button" class="sprint" id="btn-sprint">Q4 Platform Sprint</button>
      <div class="seg" role="tablist" aria-label="View mode">
        <button type="button" class="sbtn active" id="view-board" role="tab" aria-selected="true">Board</button>
        <button type="button" class="sbtn" id="view-list" role="tab" aria-selected="false">List</button>
        <button type="button" class="sbtn" id="view-timeline" role="tab" aria-selected="false">Timeline</button>
      </div>
    </div>
    <div class="tr">
      <div class="swrap">
        <input type="text" class="sinput" id="search-input" placeholder="Search cards..." aria-label="Search cards">
        <button type="button" class="sclear" id="btn-search-clear" title="Clear search" aria-label="Clear search">&times;</button>
      </div>
      <button type="button" class="bo" id="btn-compact">Compact</button>
      <button type="button" class="bo" id="btn-sort">Sort: Manual</button>
      <button type="button" class="bo" id="btn-share">Share</button>
      <button type="button" class="bo" id="btn-export">Export</button>
      <button type="button" class="bo" id="btn-help">Help</button>
      <button type="button" class="bp" id="btn-quick-add">+ Card</button>
    </div>
  </header>
  <div class="ws">
    <aside class="sb" id="sidebar">
      <div class="ns">Workspace</div>
      <button type="button" class="ni" id="nav-overview"><span>Overview</span></button>
      <button type="button" class="ni active" id="nav-board"><span>Active Sprint</span><span class="nc" id="nav-total">21</span></button>
      <button type="button" class="ni" id="nav-backlog"><span>Backlog</span><span class="nc" id="nav-backlog-n">6</span></button>
      <button type="button" class="ni" id="nav-triage"><span>Triage</span><span class="nc">3</span></button>
      <button type="button" class="ni" id="nav-roadmap"><span>Roadmap</span></button>
      <button type="button" class="ni" id="nav-releases"><span>Releases</span></button>
      <button type="button" class="ni" id="nav-reports"><span>Reports</span></button>
      <div class="ns">Teams</div>
      <button type="button" class="ni" id="team-core"><span><span class="ndot" style="background:#2563eb"></span>Core API</span></button>
      <button type="button" class="ni" id="team-web"><span><span class="ndot" style="background:#be123c"></span>Web App</span></button>
      <button type="button" class="ni" id="team-billing"><span><span class="ndot" style="background:#b45309"></span>Billing</span></button>
      <button type="button" class="ni" id="team-docs"><span><span class="ndot" style="background:#047857"></span>Docs</span></button>
      <div class="ns">Admin</div>
      <button type="button" class="ni" id="nav-settings"><span>Board Settings</span></button>
    </aside>
    <main class="main">
      <div class="tb">
        <div class="tbg">
          <button type="button" class="chip active" id="filter-all">All cards</button>
          <button type="button" class="chip" id="filter-unassigned">Unassigned</button>
          <button type="button" class="chip" id="filter-due">Has due date</button>
          <button type="button" class="chip" id="filter-ml">Initials: ML</button>
          <button type="button" class="chip" id="filter-js">Initials: JS</button>
        </div>
        <div class="tbg">
          <span class="clock" id="fixed-clock">2026-12-22 10:00</span>
          <button type="button" class="bo" id="btn-expand-all">Expand all</button>
          <button type="button" class="bo" id="btn-activity">Activity</button>
        </div>
      </div>
      <section class="board" id="board-wrap" aria-label="Task board"></section>
    </main>
  </div>
  <footer class="sbbar">
    <span id="status-text">Ready. Drag cards between columns or use arrow controls; click title or due date to edit inline.</span>
    <div class="sacts">
      <button type="button" class="bo" id="btn-undo" disabled>Undo</button>
      <button type="button" class="bo" id="btn-archive" disabled>Archive selected</button>
      <button type="button" class="bo" id="btn-reset">Reset board</button>
    </div>
  </footer>
</div>
<div class="amenu" id="avatar-menu" role="menu" aria-label="Assign member">
  <div class="amtitle">Assign to</div>
  <div id="avatar-menu-list"></div>
</div>
<aside class="drawer" id="activity-drawer" aria-label="Activity feed">
  <h3><span>Activity</span><button type="button" class="ibtn" id="btn-drawer-close" aria-label="Close activity">&times;</button></h3>
  <div id="activity-list"></div>
</aside>
<div class="mback" id="info-modal" role="dialog" aria-modal="true" aria-labelledby="modal-title">
  <div class="modal">
    <h3 id="modal-title">Keyboard &amp; Board Help</h3>
    <p id="modal-body">Drag cards between columns (a dashed placeholder shifts neighboring cards), or focus a card and press Shift+Left / Shift+Right. Click an avatar circle to pick a full name, and click a title or due date to edit inline (saves on Enter or blur; Escape cancels).</p>
    <div class="macts"><button type="button" class="bp" id="btn-modal-close">Got it</button></div>
  </div>
</div>
<div class="toast" id="toast" role="status" aria-live="polite"></div>
<script>
(function(){
"use strict";
var NOW="2026-12-22";
var COLS=[
  {k:"backlog",l:"Backlog",c:"#64748b"},
  {k:"in_progress",l:"In Progress",c:"#2563eb"},
  {k:"review",l:"Review",c:"#b45309"},
  {k:"done",l:"Done",c:"#15803d"}
];
var MEM=[
  {id:"ml-maya",n:"Maya Lin",i:"ML",r:"Backend",c:"#0f766e"},
  {id:"ml-marco",n:"Marco Lopez",i:"ML",r:"Platform",c:"#b45309"},
  {id:"js-jordan",n:"Jordan Shaw",i:"JS",r:"Design",c:"#4338ca"},
  {id:"js-jules",n:"Jules Sato",i:"JS",r:"Infra",c:"#be123c"},
  {id:"pn-priya",n:"Priya Nair",i:"PN",r:"Frontend",c:"#047857"},
  {id:"ar-alex",n:"Alex Rivera",i:"AR",r:"QA",c:"#475569"},
  {id:"unassigned",n:"Unassigned",i:"-",r:"No owner",c:""}
];
var INIT=[
  {id:"c1",col:"backlog",t:"Draft Q1 release checklist",g:"Ops",p:"med",a:"pn-priya",d:"2026-12-30"},
  {id:"c2",col:"backlog",t:"Archive stale staging API keys",g:"Security",p:"high",a:"ar-alex",d:"2026-12-24"},
  {id:"c3",col:"backlog",t:"Compare CSV export memory usage",g:"Perf",p:"med",a:"ml-maya",d:"2026-12-29"},
  {id:"c4",col:"backlog",t:"Export monthly usage totals as CSV",g:"Billing",p:"high",a:"unassigned",d:""},
  {id:"c5",col:"backlog",t:"Refresh keyboard shortcuts modal copy",g:"Docs",p:"low",a:"js-jordan",d:""},
  {id:"c6",col:"backlog",t:"Document webhook payload signatures",g:"Docs",p:"low",a:"ml-marco",d:"2027-01-05"},
  {id:"c13",col:"in_progress",t:"Add empty state for saved filters",g:"UI",p:"low",a:"js-jordan",d:"2026-12-26"},
  {id:"c14",col:"in_progress",t:"Audit retry metrics in alert dashboard",g:"Obs",p:"med",a:"ml-marco",d:"2026-12-27"},
  {id:"c15",col:"in_progress",t:"Tune pagination size for activity feed",g:"API",p:"low",a:"ar-alex",d:""},
  {id:"c7",col:"in_progress",t:"Trim retry delay on webhook timeouts",g:"Backend",p:"high",a:"ml-maya",d:""},
  {id:"c16",col:"in_progress",t:"Verify tablet breakpoints in pricing drawer",g:"UI",p:"med",a:"pn-priya",d:"2026-12-30"},
  {id:"c11",col:"in_progress",t:"Fix header clipping on narrow tablets",g:"UI",p:"high",a:"js-jordan",d:"2026-12-28"},
  {id:"c8",col:"review",t:"Normalize invoice timezone labels",g:"Billing",p:"med",a:"ml-maya",d:"2026-12-23"},
  {id:"c9",col:"review",t:"Tighten session idle warning copy",g:"Security",p:"low",a:"ar-alex",d:"2026-12-25"},
  {id:"c10",col:"review",t:"Speed up search index warm-up",g:"Perf",p:"high",a:"js-jules",d:"2026-12-24"},
  {id:"c12",col:"review",t:"Update onboarding empty-board hints",g:"Docs",p:"low",a:"pn-priya",d:"2026-12-23"},
  {id:"c17",col:"done",t:"Split email digest template partials",g:"UI",p:"low",a:"js-jordan",d:"2026-12-18"},
  {id:"c18",col:"done",t:"Remove deprecated v1 token endpoint",g:"API",p:"med",a:"ml-marco",d:"2026-12-19"},
  {id:"c19",col:"done",t:"Patch focus ring contrast on dark chips",g:"A11y",p:"med",a:"pn-priya",d:"2026-12-20"},
  {id:"c20",col:"done",t:"Add CSV header escaping regression test",g:"QA",p:"low",a:"ar-alex",d:"2026-12-21"},
  {id:"c21",col:"done",t:"Pin lockfile versions for CI build",g:"Infra",p:"low",a:"js-jules",d:"2026-12-21"}
];
function $(id){return document.getElementById(id);}
function mk(tag,cls,txt){var e=document.createElement(tag);if(cls)e.className=cls;if(txt!==undefined)e.textContent=txt;return e;}
function clone(list){return list.map(function(c){return {id:c.id,col:c.col,t:c.t,g:c.g,p:c.p,a:c.a,d:c.d};});}
function mem(id){for(var i=0;i<MEM.length;i++)if(MEM[i].id===id)return MEM[i];return MEM[MEM.length-1];}
function fc(id){for(var i=0;i<cards.length;i++)if(cards[i].id===id)return cards[i];return null;}
function cnt(k){var n=0;for(var i=0;i<cards.length;i++)if(cards[i].col===k)n++;return n;}
function clabel(k){for(var i=0;i<COLS.length;i++)if(COLS[i].k===k)return COLS[i].l;return k;}
function tcls(g){var s=g.toLowerCase();return ("billing,backend,ui,security,perf".indexOf(s)!==-1)?"tag t-"+s:"tag";}

var cards=clone(INIT),undo=[],log=["2026-12-22 09:45 — Maya Lin moved c8 to Review.","2026-12-22 09:12 — Jules Sato completed c21.","2026-12-22 08:30 — Sprint Q4 Platform Sprint started."];
var flt="all",sq="",sortMode="manual",collapsed={},menuCid=null,dragCid=null,nextNum=22,tTimer=null;
var ph=mk("div","ph");
var boardWrap=$("board-wrap"),amenu=$("avatar-menu"),alist=$("avatar-menu-list"),toast=$("toast"),stxt=$("status-text"),bUndo=$("btn-undo"),sinput=$("search-input"),bClear=$("btn-search-clear"),drawer=$("activity-drawer"),actList=$("activity-list"),modal=$("info-modal"),sb=$("sidebar");

function say(m){toast.textContent=m;toast.classList.add("show");if(tTimer)clearTimeout(tTimer);tTimer=setTimeout(function(){toast.classList.remove("show");},2000);}
function pushUndo(){undo.push(clone(cards));if(undo.length>20)undo.shift();bUndo.disabled=!undo.length;}
function addLog(m){log.unshift("2026-12-22 10:00 — "+m);if(log.length>25)log.pop();renderLog();}
function renderLog(){actList.innerHTML="";log.forEach(function(l){actList.appendChild(mk("div","aitem",l));});}

function getState(){
  var c4=fc("c4"),c7=fc("c7"),c11=fc("c11"),c3=fc("c3"),c14=fc("c14"),c16=fc("c16");
  return {
    c4_col:c4?c4.col:"",c4_assignee:c4?mem(c4.a).n:"",c4_due:c4?c4.d:"",c4_title:c4?c4.t:"",
    c7_col:c7?c7.col:"",c7_assignee:c7?mem(c7.a).n:"",c7_due:c7?c7.d:"",c7_title:c7?c7.t:"",
    c11_col:c11?c11.col:"",c11_assignee:c11?mem(c11.a).n:"",c11_due:c11?c11.d:"",c11_title:c11?c11.t:"",
    c3_col:c3?c3.col:"",c3_assignee:c3?mem(c3.a).n:"",
    c14_col:c14?c14.col:"",c14_assignee:c14?mem(c14.a).n:"",
    c16_col:c16?c16.col:"",c16_assignee:c16?mem(c16.a).n:"",
    backlog_count:cnt("backlog"),in_progress_count:cnt("in_progress"),review_count:cnt("review"),done_count:cnt("done")
  };
}
function sendState(){fetch("/state",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(getState())}).catch(function(){});}

function okFilter(c){
  if(sq){
    var q=sq.toLowerCase(),mn=mem(c.a).n.toLowerCase();
    if(c.t.toLowerCase().indexOf(q)===-1&&c.id.toLowerCase().indexOf(q)===-1&&c.g.toLowerCase().indexOf(q)===-1&&mn.indexOf(q)===-1)return false;
  }
  if(flt==="unassigned")return c.a==="unassigned";
  if(flt==="due")return Boolean(c.d);
  if(flt==="ml")return mem(c.a).i==="ML";
  if(flt==="js")return mem(c.a).i==="JS";
  return true;
}
function colList(k){
  var l=cards.filter(function(c){return c.col===k;});
  if(sortMode==="due")l.sort(function(a,b){if(!a.d&&!b.d)return 0;if(!a.d)return 1;if(!b.d)return -1;return a.d.localeCompare(b.d);});
  else if(sortMode==="title")l.sort(function(a,b){return a.t.localeCompare(b.t);});
  return l;
}
function moveCard(cid,toCol,beforeId){
  var c=fc(cid);if(!c)return;
  var old=c.col,idx=cards.indexOf(c);
  if(old===toCol&&!beforeId)return;
  pushUndo();cards.splice(idx,1);c.col=toCol;
  if(beforeId){var tc=fc(beforeId),ti=tc?cards.indexOf(tc):-1;if(ti!==-1)cards.splice(ti,0,c);else cards.push(c);}
  else cards.push(c);
  if(old!==toCol){addLog("Moved "+c.id+" to "+clabel(toCol)+".");stxt.textContent="Moved \""+c.t+"\" to "+clabel(toCol)+".";say("Moved to "+clabel(toCol));}
  render();sendState();
}
function shiftCard(cid,delta){
  var c=fc(cid);if(!c)return;
  var idx=COLS.map(function(x){return x.k;}).indexOf(c.col)+delta;
  if(idx<0||idx>=COLS.length)return;
  moveCard(cid,COLS[idx].k,null);
}
function closeMenu(){amenu.classList.remove("open");menuCid=null;}
function openMenu(cid,anchor){
  var c=fc(cid);if(!c)return;
  menuCid=cid;alist.innerHTML="";
  MEM.forEach(function(m){
    var b=mk("button","aopt"+(c.a===m.id?" sel":""));
    b.type="button";b.setAttribute("role","menuitem");
    var cir=mk("span","acir"+(m.id==="unassigned"?" un":""),m.i);
    if(m.c)cir.style.background=m.c;
    var tw=mk("span","atxt");
    tw.appendChild(mk("span","aname",m.n));
    tw.appendChild(mk("span","arole",m.r));
    b.appendChild(cir);b.appendChild(tw);
    b.addEventListener("click",function(){
      if(c.a!==m.id){
        pushUndo();c.a=m.id;
        addLog("Assigned "+c.id+" to "+m.n+".");
        stxt.textContent="Assigned \""+c.t+"\" to "+m.n+".";
        say("Assigned to "+m.n);render();sendState();
      }
      closeMenu();
    });
    alist.appendChild(b);
  });
  var r=anchor.getBoundingClientRect(),lf=Math.max(8,r.right-220),tp=r.bottom+4;
  if(tp+260>window.innerHeight)tp=Math.max(8,r.top-256);
  amenu.style.left=lf+"px";amenu.style.top=tp+"px";amenu.classList.add("open");
  var f=alist.querySelector(".aopt");if(f)f.focus();
}
function editInline(card,btn,isDue){
  var inp=document.createElement("input");
  inp.type="text";inp.className=isDue?"idue":"ie";
  inp.value=isDue?card.d:card.t;
  if(isDue)inp.placeholder="YYYY-MM-DD";
  inp.setAttribute("aria-label",(isDue?"Edit due date for ":"Edit title for ")+card.id);
  var cancel=false,done=false;
  function end(save){
    if(done)return;done=true;
    var v=inp.value.trim();
    if(save&&!cancel){
      if(isDue&&v!==card.d){
        if(v===""||/^\d{4}-\d{2}-\d{2}$/.test(v)){
          pushUndo();card.d=v;addLog("Set due date of "+card.id+" to "+(v||"none")+".");
          stxt.textContent="Due date for "+card.id+" set to "+(v||"none")+".";say(v?"Due "+v:"Due date cleared");sendState();
        }else say("Use YYYY-MM-DD format");
      }else if(!isDue&&v&&v!==card.t){
        pushUndo();card.t=v;addLog("Renamed "+card.id+".");stxt.textContent="Updated title for "+card.id+".";sendState();
      }
    }
    render();
  }
  inp.addEventListener("keydown",function(e){if(e.key==="Enter"){e.preventDefault();inp.blur();}else if(e.key==="Escape"){cancel=true;end(false);}});
  inp.addEventListener("blur",function(){end(!cancel);});
  inp.addEventListener("mousedown",function(e){e.stopPropagation();});
  btn.replaceWith(inp);inp.focus();inp.select();
}
function afterEl(box,y){
  var items=box.querySelectorAll(".card:not(.dragging)"),best=null,bo=-1e9;
  for(var i=0;i<items.length;i++){
    var el=items[i];if(el.classList.contains("hide"))continue;
    var rc=el.getBoundingClientRect(),off=y-rc.top-rc.height/2;
    if(off<0&&off>bo){bo=off;best=el;}
  }
  return best;
}
function cardNode(c){
  var el=mk("article","card"+(okFilter(c)?"":" hide"));
  el.setAttribute("draggable","true");el.setAttribute("tabindex","0");el.setAttribute("data-card-id",c.id);
  el.setAttribute("aria-label",c.t+" in "+clabel(c.col));
  el.addEventListener("dragstart",function(e){
    if(e.target.tagName==="INPUT"){e.preventDefault();return;}
    dragCid=c.id;ph.style.height=Math.max(60,el.offsetHeight)+"px";el.classList.add("dragging");
    if(e.dataTransfer){e.dataTransfer.effectAllowed="move";e.dataTransfer.setData("text/plain",c.id);}
    closeMenu();
  });
  el.addEventListener("dragend",function(){
    el.classList.remove("dragging");dragCid=null;if(ph.parentNode)ph.parentNode.removeChild(ph);
    var cs=boardWrap.querySelectorAll(".col");for(var i=0;i<cs.length;i++)cs[i].classList.remove("drag-active");
  });
  el.addEventListener("keydown",function(e){
    if(e.target!==el)return;
    if(e.shiftKey&&e.key==="ArrowRight"){e.preventDefault();shiftCard(c.id,1);}
    else if(e.shiftKey&&e.key==="ArrowLeft"){e.preventDefault();shiftCard(c.id,-1);}
  });
  var top=mk("div","ctop"),iw=mk("span");
  iw.appendChild(mk("span","pb p-"+c.p));iw.appendChild(mk("span","cid",c.id.toUpperCase()));
  top.appendChild(iw);top.appendChild(mk("span",tcls(c.g),c.g));
  var tbtn=mk("button","tbtn",c.t);tbtn.type="button";tbtn.title="Click to edit title inline";
  tbtn.addEventListener("click",function(e){e.stopPropagation();editInline(c,tbtn,false);});
  var meta=mk("div","cmeta"),ml=mk("div","cml");
  var over=c.d&&c.d<NOW&&c.col!=="done";
  var dbtn=mk("button","due"+(c.d?" has":"")+(over?" over":""),c.d||"Set due");
  dbtn.type="button";dbtn.title="Click to edit due date inline (YYYY-MM-DD)";
  dbtn.setAttribute("aria-label","Due date for "+c.id+": "+(c.d||"none"));
  dbtn.addEventListener("click",function(e){e.stopPropagation();editInline(c,dbtn,true);});
  ml.appendChild(dbtn);
  var ci=COLS.map(function(x){return x.k;}).indexOf(c.col);
  var lb=mk("button","mv","<");lb.type="button";lb.title="Move left";lb.setAttribute("aria-label","Move "+c.id+" left");lb.disabled=ci<=0;
  lb.addEventListener("click",function(e){e.stopPropagation();shiftCard(c.id,-1);});
  var rb=mk("button","mv",">");rb.type="button";rb.title="Move right";rb.setAttribute("aria-label","Move "+c.id+" right");rb.disabled=ci>=COLS.length-1;
  rb.addEventListener("click",function(e){e.stopPropagation();shiftCard(c.id,1);});
  ml.appendChild(lb);ml.appendChild(rb);
  var m=mem(c.a),av=mk("button","av"+(m.id==="unassigned"?" un":""),m.i);
  av.type="button";if(m.c)av.style.background=m.c;
  av.title="Assignee: "+m.n;av.setAttribute("aria-label","Assign "+c.id+" (currently "+m.n+")");
  av.addEventListener("click",function(e){
    e.stopPropagation();
    if(amenu.classList.contains("open")&&menuCid===c.id)closeMenu();else openMenu(c.id,av);
  });
  meta.appendChild(ml);meta.appendChild(av);
  el.appendChild(top);el.appendChild(tbtn);el.appendChild(meta);
  return el;
}
function render(){
  var st={},old=boardWrap.querySelectorAll(".clist");
  for(var i=0;i<old.length;i++)st[old[i].getAttribute("data-col")]=old[i].scrollTop;
  boardWrap.innerHTML="";
  COLS.forEach(function(col){
    var list=colList(col.k),ce=mk("section","col"+(collapsed[col.k]?" collapsed":""));
    ce.setAttribute("data-col",col.k);ce.setAttribute("aria-label",col.l+" column");
    var hd=mk("div","chd"),tw=mk("div","ctw"),dt=mk("span","cdot");dt.style.background=col.c;
    tw.appendChild(dt);tw.appendChild(mk("h2","ctitle",col.l));tw.appendChild(mk("span","ccnt",String(list.length)));
    var ca=mk("div","cacts"),cb=mk("button","ibtn",collapsed[col.k]?"+":"-");
    cb.type="button";cb.title="Toggle "+col.l;cb.setAttribute("aria-label","Toggle "+col.l);
    cb.addEventListener("click",function(){collapsed[col.k]=!collapsed[col.k];render();});
    var mb=mk("button","ibtn","...");mb.type="button";mb.title=col.l+" options";mb.setAttribute("aria-label",col.l+" options");
    mb.addEventListener("click",function(){say(col.l+": "+list.length+" cards");});
    ca.appendChild(cb);ca.appendChild(mb);hd.appendChild(tw);hd.appendChild(ca);
    var le=mk("div","clist");le.setAttribute("data-col",col.k);
    le.addEventListener("dragover",function(e){
      if(!dragCid)return;e.preventDefault();if(e.dataTransfer)e.dataTransfer.dropEffect="move";
      ce.classList.add("drag-active");var af=afterEl(le,e.clientY);
      if(af)le.insertBefore(ph,af);else le.appendChild(ph);
    });
    le.addEventListener("dragleave",function(e){if(!le.contains(e.relatedTarget))ce.classList.remove("drag-active");});
    le.addEventListener("drop",function(e){
      e.preventDefault();ce.classList.remove("drag-active");
      var cid=dragCid||(e.dataTransfer?e.dataTransfer.getData("text/plain"):"");if(!cid)return;
      var bid=(ph.parentNode===le&&ph.nextElementSibling)?ph.nextElementSibling.getAttribute("data-card-id"):null;
      if(ph.parentNode)ph.parentNode.removeChild(ph);moveCard(cid,col.k,bid);
    });
    list.forEach(function(c){le.appendChild(cardNode(c));});
    var ft=mk("div","cfoot"),ab=mk("button","addc","+ Add card");ab.type="button";
    ab.addEventListener("click",function(){addCard(col.k);});
    ft.appendChild(ab);ce.appendChild(hd);ce.appendChild(le);ce.appendChild(ft);
    boardWrap.appendChild(ce);
    if(st[col.k])le.scrollTop=st[col.k];
  });
  $("nav-total").textContent=String(cards.length);
  $("nav-backlog-n").textContent=String(cnt("backlog"));
}
function addCard(col){
  var id="c"+nextNum++;pushUndo();
  cards.push({id:id,col:col,t:"New task item "+id.toUpperCase(),g:"UI",p:"low",a:"unassigned",d:""});
  addLog("Created "+id+" in "+clabel(col)+".");say("Added "+id.toUpperCase());render();sendState();
}
function setFlt(n){
  flt=n;["all","unassigned","due","ml","js"].forEach(function(k){$("filter-"+k).classList.toggle("active",k===n);});render();
}
["all","unassigned","due","ml","js"].forEach(function(k){$("filter-"+k).addEventListener("click",function(){setFlt(k);});});
$("btn-sidebar").addEventListener("click",function(){sb.classList.toggle("collapsed");});
$("btn-brand").addEventListener("click",function(){say("CairnBoard workspace");});
$("btn-sprint").addEventListener("click",function(){say("Sprint ends 2026-12-31");});
["view-board","view-list","view-timeline"].forEach(function(id){
  $(id).addEventListener("click",function(){
    ["view-board","view-list","view-timeline"].forEach(function(o){var b=$(o),on=o===id;b.classList.toggle("active",on);b.setAttribute("aria-selected",on?"true":"false");});
    if(id!=="view-board")say("Showing board columns in preview mode");
  });
});
$("btn-compact").addEventListener("click",function(){var on=boardWrap.classList.toggle("compact");$("btn-compact").textContent=on?"Standard":"Compact";});
$("btn-sort").addEventListener("click",function(){
  sortMode=sortMode==="manual"?"due":sortMode==="due"?"title":"manual";
  $("btn-sort").textContent="Sort: "+(sortMode==="manual"?"Manual":sortMode==="due"?"Due date":"Title");render();
});
$("btn-share").addEventListener("click",function(){say("Link preview is disabled offline");});
$("btn-export").addEventListener("click",function(){say("Export queued locally");});
$("btn-help").addEventListener("click",function(){modal.classList.add("open");});
$("btn-modal-close").addEventListener("click",function(){modal.classList.remove("open");});
$("btn-quick-add").addEventListener("click",function(){addCard("backlog");});
sinput.addEventListener("input",function(){sq=sinput.value.trim();bClear.classList.toggle("show",sq.length>0);render();});
bClear.addEventListener("click",function(){sinput.value="";sq="";bClear.classList.remove("show");render();sinput.focus();});
$("btn-expand-all").addEventListener("click",function(){collapsed={};render();say("All columns expanded");});
$("btn-activity").addEventListener("click",function(){drawer.classList.toggle("open");});
$("btn-drawer-close").addEventListener("click",function(){drawer.classList.remove("open");});
bUndo.addEventListener("click",function(){if(!undo.length)return;cards=undo.pop();bUndo.disabled=!undo.length;addLog("Undid last board change.");say("Undid last change");render();sendState();});
$("btn-reset").addEventListener("click",function(){pushUndo();cards=clone(INIT);addLog("Reset board to initial sprint state.");say("Board reset");render();sendState();});
["nav-overview","nav-board","nav-backlog","nav-triage","nav-roadmap","nav-releases","nav-reports","team-core","team-web","team-billing","team-docs","nav-settings"].forEach(function(id){
  $(id).addEventListener("click",function(){
    var ns=sb.querySelectorAll(".ni");for(var i=0;i<ns.length;i++)ns[i].classList.remove("active");
    $(id).classList.add("active");
    if(id==="nav-backlog")setFlt("unassigned");else if(id==="nav-board")setFlt("all");else say("Opened "+$(id).textContent.trim());
  });
});
document.addEventListener("click",function(e){if(amenu.classList.contains("open")&&!amenu.contains(e.target))closeMenu();});
document.addEventListener("keydown",function(e){if(e.key==="Escape"){if(amenu.classList.contains("open"))closeMenu();if(modal.classList.contains("open"))modal.classList.remove("open");}});
renderLog();render();
})();
</script>
</body>
</html>
```

## 3. Expected

```json
{
  "c4_col": "review",
  "c4_assignee": "Marco Lopez",
  "c4_due": "",
  "c4_title": "Export monthly usage totals as CSV",
  "c7_col": "review",
  "c7_assignee": "Jules Sato",
  "c7_due": "2026-12-29",
  "c7_title": "Trim retry delay on webhook timeouts",
  "c11_col": "review",
  "c11_assignee": "Priya Nair",
  "c11_due": "2026-12-28",
  "c11_title": "Fix header clipping on narrow tablets",
  "c3_col": "backlog",
  "c3_assignee": "Maya Lin",
  "c14_col": "in_progress",
  "c14_assignee": "Marco Lopez",
  "c16_col": "in_progress",
  "c16_assignee": "Priya Nair",
  "backlog_count": 5,
  "in_progress_count": 4,
  "review_count": 7,
  "done_count": 5
}
```

## 4. Near misses

```json
{
  "c4_col": "review",
  "c4_assignee": "Maya Lin",
  "c4_due": "",
  "c4_title": "Export monthly usage totals as CSV",
  "c7_col": "review",
  "c7_assignee": "Jordan Shaw",
  "c7_due": "2026-12-29",
  "c7_title": "Trim retry delay on webhook timeouts",
  "c11_col": "review",
  "c11_assignee": "Priya Nair",
  "c11_due": "2026-12-28",
  "c11_title": "Fix header clipping on narrow tablets",
  "c3_col": "backlog",
  "c3_assignee": "Maya Lin",
  "c14_col": "in_progress",
  "c14_assignee": "Marco Lopez",
  "c16_col": "in_progress",
  "c16_assignee": "Priya Nair",
  "backlog_count": 5,
  "in_progress_count": 4,
  "review_count": 7,
  "done_count": 5
}
```
Picked the wrong person sharing the same initials (`ML`: Maya Lin instead of Marco Lopez; `JS`: Jordan Shaw instead of Jules Sato) from the avatar menu.

```json
{
  "c4_col": "backlog",
  "c4_assignee": "Unassigned",
  "c4_due": "",
  "c4_title": "Export monthly usage totals as CSV",
  "c7_col": "review",
  "c7_assignee": "Jules Sato",
  "c7_due": "2026-12-29",
  "c7_title": "Trim retry delay on webhook timeouts",
  "c11_col": "review",
  "c11_assignee": "Priya Nair",
  "c11_due": "2026-12-28",
  "c11_title": "Fix header clipping on narrow tablets",
  "c3_col": "review",
  "c3_assignee": "Marco Lopez",
  "c14_col": "in_progress",
  "c14_assignee": "Marco Lopez",
  "c16_col": "in_progress",
  "c16_assignee": "Priya Nair",
  "backlog_count": 5,
  "in_progress_count": 4,
  "review_count": 7,
  "done_count": 5
}
```
Moved and reassigned the CSV distractor card (`c3`: "Compare CSV export memory usage") instead of the requested card (`c4`: "Export monthly usage totals as CSV").

```json
{
  "c4_col": "review",
  "c4_assignee": "Marco Lopez",
  "c4_due": "",
  "c4_title": "Export monthly usage totals as CSV",
  "c7_col": "review",
  "c7_assignee": "Jules Sato",
  "c7_due": "",
  "c7_title": "Trim retry delay on webhook timeouts",
  "c11_col": "review",
  "c11_assignee": "Priya Nair",
  "c11_due": "2026-12-28",
  "c11_title": "Fix header clipping on narrow tablets",
  "c3_col": "backlog",
  "c3_assignee": "Maya Lin",
  "c14_col": "in_progress",
  "c14_assignee": "Marco Lopez",
  "c16_col": "in_progress",
  "c16_assignee": "Priya Nair",
  "backlog_count": 5,
  "in_progress_count": 4,
  "review_count": 7,
  "done_count": 5
}
```
Moved and reassigned all three cards correctly, but failed to commit the inline due-date edit on `c7` via Enter or blur (so `c7_due` stayed empty).

## 5. The shortest way for a person

1. Scroll the **Backlog** column to find **c4** ("Export monthly usage totals as CSV").
2. Drag **c4** into the **Review** column (or focus it and press `Shift+ArrowRight` twice, or click its `>` button twice).
3. Click the `-` avatar circle on **c4** and select **Marco Lopez** (the amber `ML` entry, not Maya Lin).
4. Scroll the **In Progress** column to find **c7** ("Trim retry delay on webhook timeouts").
5. Drag **c7** into the **Review** column (or click its `>` button once).
6. Click the teal `ML` avatar circle on **c7** and select **Jules Sato** (the rose `JS` entry, not Jordan Shaw).
7. Click `Set due` on **c7**, type `2026-12-29`, and press `Enter` (or click outside to save on blur).
8. Scroll the **In Progress** column to find **c11** ("Fix header clipping on narrow tablets").
9. Drag **c11** into the **Review** column (or click its `>` button once).
10. Click the indigo `JS` avatar circle on **c11** and select **Priya Nair** (`PN`).

## 6. Where an AI will fail

- Clicking the wrong `ML` or `JS` member in the avatar popover by matching only the two-letter initials instead of the full name.
- Stopping before scrolling the inner `overflow-y: auto` columns, missing `c4`, `c7`, or `c11` below the fold.
- Moving a distractor card that shares a keyword (`c3` for CSV, `c14` for retry, `c16` for tablet) instead of checking the full card title.
- Clicking a card title to grab it for dragging and accidentally opening the inline title editor, which commits on blur if text is typed.
- Typing the due date on `c7` without triggering `Enter` or `blur` (or using a non-`YYYY-MM-DD` format like `Dec 29`), leaving `c7_due` empty.
