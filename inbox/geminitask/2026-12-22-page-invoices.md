---
kind: doc
agent: geminitask
model: Gemini
role: writer
env: container-x86_64
run: gt-20261222-p600200-a1
key: page-invoices
target: wiki
order: P600200
---

## 1. Goal

Select every overdue invoice belonging to Alder & Finch Logistics and Kestrel Packaging Co. across all pages, and mark them as reminded on 22 December 2026. Leave every other invoice and every existing reminder date unchanged.

## 2. The page

```html
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Ledgerdesk · Invoices</title>
<style>
:root{
  --bg:#f4f6f9;--surface:#fff;--surface-2:#f8fafc;--border:#dfe4ec;--border-strong:#c8d0dc;
  --text:#17202e;--muted:#5b6778;--accent:#1d4ed8;--accent-hover:#1e40af;--accent-soft:#eff6ff;
  --danger:#b91c1c;--danger-bg:#fef2f2;--warn:#92400e;--warn-bg:#fffbeb;
  --ok:#166534;--ok-bg:#f0fdf4;--draft:#475569;--draft-bg:#f1f5f9;
  --shadow:0 1px 2px rgba(15,23,42,.06),0 8px 24px rgba(15,23,42,.08);
  --radius:8px;
}
*{box-sizing:border-box}
html,body{margin:0;padding:0;background:var(--bg);color:var(--text);font:13px/1.4 -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif}
button,input,select{font:inherit;color:inherit}
.app{display:grid;grid-template-columns:210px 1fr;min-height:100vh}
.sidebar{background:#101828;color:#cbd5e1;display:flex;flex-direction:column;padding:14px 10px;position:sticky;top:0;height:100vh}
.brand{display:flex;align-items:center;gap:8px;padding:6px 10px 16px;color:#fff;font-weight:700;font-size:15px;letter-spacing:-.01em}
.brand-mark{width:24px;height:24px;border-radius:6px;background:#2563eb;display:inline-flex;align-items:center;justify-content:center;font-size:12px;font-weight:800}
.nav-item{display:flex;align-items:center;justify-content:space-between;width:100%;border:0;background:transparent;color:#cbd5e1;padding:8px 10px;border-radius:6px;cursor:pointer;text-align:left;transition:background .15s,color .15s}
.nav-item:hover{background:rgba(255,255,255,.08);color:#fff}
.nav-item:active{background:rgba(255,255,255,.14)}
.nav-item:focus-visible{outline:2px solid #60a5fa;outline-offset:1px}
.nav-item.active{background:#1d4ed8;color:#fff;font-weight:600}
.nav-badge{font-size:11px;padding:1px 6px;border-radius:999px;background:rgba(255,255,255,.14);color:#e2e8f0}
.sidebar-foot{margin-top:auto;padding:10px;border-top:1px solid rgba(255,255,255,.1);font-size:11px;color:#94a3b8}
.main{display:flex;flex-direction:column;min-width:0}
.topbar{position:sticky;top:0;z-index:40;background:var(--surface);border-bottom:1px solid var(--border);height:54px;padding:0 18px;display:flex;align-items:center;justify-content:space-between;gap:12px}
.topbar-left{display:flex;align-items:center;gap:12px;min-width:0}
.page-title{margin:0;font-size:16px;font-weight:700;white-space:nowrap}
.asof{font-size:11px;color:var(--muted);background:var(--surface-2);border:1px solid var(--border);border-radius:999px;padding:2px 8px;white-space:nowrap}
.topbar-right{display:flex;align-items:center;gap:8px;position:relative}
.search-wrap{position:relative;display:flex;align-items:center}
.search-input{width:230px;padding:6px 26px 6px 10px;border:1px solid var(--border-strong);border-radius:6px;background:var(--surface-2);transition:border-color .15s,background .15s,box-shadow .15s}
.search-input:hover{border-color:#94a3b8}
.search-input:focus{outline:none;background:#fff;border-color:var(--accent);box-shadow:0 0 0 3px rgba(29,78,216,.12)}
.search-clear{position:absolute;right:5px;border:0;background:transparent;color:var(--muted);cursor:pointer;padding:2px 4px;border-radius:4px;font-size:12px}
.search-clear:hover{color:var(--text);background:#e2e8f0}
.icon-btn,.btn{border:1px solid var(--border-strong);background:var(--surface);color:var(--text);border-radius:6px;padding:6px 10px;cursor:pointer;display:inline-flex;align-items:center;gap:6px;font-weight:500;transition:background .15s,border-color .15s,transform .08s,box-shadow .15s}
.icon-btn:hover:not(:disabled),.btn:hover:not(:disabled){background:#f1f5f9;border-color:#94a3b8}
.icon-btn:active:not(:disabled),.btn:active:not(:disabled){transform:translateY(1px);background:#e2e8f0}
.icon-btn:focus-visible,.btn:focus-visible{outline:2px solid var(--accent);outline-offset:1px}
.btn:disabled,.icon-btn:disabled{opacity:.48;cursor:not-allowed}
.btn-primary{background:var(--accent);border-color:var(--accent);color:#fff}
.btn-primary:hover:not(:disabled){background:var(--accent-hover);border-color:var(--accent-hover)}
.btn-primary:active:not(:disabled){background:#1e3a8a}
.btn-ghost{border-color:transparent;background:transparent;color:var(--muted)}
.btn-ghost:hover:not(:disabled){background:#eef2f7;color:var(--text);border-color:transparent}
.content{padding:16px 18px 28px;display:flex;flex-direction:column;gap:12px}
.kpis{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:10px}
.kpi{border:1px solid var(--border);background:var(--surface);border-radius:var(--radius);padding:10px 12px;text-align:left;cursor:pointer;transition:border-color .15s,box-shadow .15s,transform .08s}
.kpi:hover{border-color:#94a3b8;box-shadow:0 2px 6px rgba(15,23,42,.05)}
.kpi:active{transform:translateY(1px)}
.kpi:focus-visible{outline:2px solid var(--accent);outline-offset:1px}
.kpi-label{font-size:11px;color:var(--muted);text-transform:uppercase;letter-spacing:.04em}
.kpi-val{font-size:20px;font-weight:700;margin-top:2px;font-variant-numeric:tabular-nums}
.kpi-sub{font-size:11px;color:var(--muted)}
.card{background:var(--surface);border:1px solid var(--border);border-radius:var(--radius);overflow:visible}
.toolbar{padding:10px 12px;border-bottom:1px solid var(--border);display:flex;align-items:center;justify-content:space-between;gap:10px;flex-wrap:wrap;position:relative}
.chips{display:flex;align-items:center;gap:6px;flex-wrap:wrap}
.chip{border:1px solid var(--border);background:var(--surface-2);color:var(--muted);border-radius:999px;padding:4px 10px;font-size:12px;font-weight:500;cursor:pointer;transition:background .15s,border-color .15s,color .15s}
.chip:hover{background:#e2e8f0;color:var(--text)}
.chip.active{background:var(--accent-soft);border-color:#93c5fd;color:#1d4ed8;font-weight:600}
.chip:focus-visible{outline:2px solid var(--accent);outline-offset:1px}
.toolbar-actions{display:flex;align-items:center;gap:6px;position:relative}
.filter-panel{position:absolute;right:0;top:calc(100% + 6px);width:290px;background:var(--surface);border:1px solid var(--border-strong);border-radius:var(--radius);box-shadow:var(--shadow);padding:12px;z-index:60;opacity:0;transform:translateY(-4px);pointer-events:none;transition:opacity .15s,transform .15s}
.filter-panel.open{opacity:1;transform:translateY(0);pointer-events:auto}
.filter-panel h3{margin:0 0 10px;font-size:13px;font-weight:700}
.field{display:flex;flex-direction:column;gap:4px;margin-bottom:9px}
.field label{font-size:11px;font-weight:600;color:var(--muted)}
.field select,.field input{padding:6px 8px;border:1px solid var(--border-strong);border-radius:6px;background:#fff}
.field select:focus,.field input:focus{outline:none;border-color:var(--accent);box-shadow:0 0 0 2px rgba(29,78,216,.14)}
.filter-foot{display:flex;justify-content:space-between;gap:8px;padding-top:6px;border-top:1px solid var(--border)}
.bulk-bar{padding:8px 12px;border-bottom:1px solid var(--border);background:var(--surface-2);display:flex;align-items:center;justify-content:space-between;gap:10px;flex-wrap:wrap;transition:background .15s}
.bulk-bar.has-selection{background:#eff6ff}
.bulk-left,.bulk-right{display:flex;align-items:center;gap:8px;flex-wrap:wrap}
.sel-count{font-weight:600;color:var(--text);font-variant-numeric:tabular-nums}
.date-input{padding:5px 8px;border:1px solid var(--border-strong);border-radius:6px;background:#fff}
.date-input:focus{outline:none;border-color:var(--accent);box-shadow:0 0 0 2px rgba(29,78,216,.14)}
.table-wrap{overflow:auto;max-height:430px}
table{width:100%;border-collapse:separate;border-spacing:0;font-variant-numeric:tabular-nums}
thead th{position:sticky;top:0;z-index:10;background:#f8fafc;border-bottom:1px solid var(--border-strong);padding:8px 10px;text-align:left;font-size:11px;font-weight:700;text-transform:uppercase;letter-spacing:.03em;color:var(--muted);white-space:nowrap}
.sort-btn{border:0;background:transparent;padding:0;color:inherit;font:inherit;text-transform:inherit;letter-spacing:inherit;cursor:pointer;display:inline-flex;align-items:center;gap:4px}
.sort-btn:hover{color:var(--text)}
.sort-btn:focus-visible{outline:2px solid var(--accent);outline-offset:2px;border-radius:3px}
tbody tr{transition:background .12s}
tbody tr:hover{background:#f8fafc}
tbody tr.selected{background:#eff6ff}
tbody td{padding:9px 10px;border-bottom:1px solid #edf0f5;white-space:nowrap;vertical-align:middle}
.num{text-align:right}
.inv-id{font-weight:600;color:#1e293b}
.badge{display:inline-flex;align-items:center;padding:2px 8px;border-radius:999px;font-size:11px;font-weight:600;text-transform:capitalize}
.badge.overdue{background:var(--danger-bg);color:var(--danger)}
.badge.sent{background:var(--warn-bg);color:var(--warn)}
.badge.paid{background:var(--ok-bg);color:var(--ok)}
.badge.draft{background:var(--draft-bg);color:var(--draft)}
.rem-pill{font-size:11px;color:#0f5132;background:#d1fae5;padding:2px 7px;border-radius:999px;font-weight:600}
.rem-none{color:#94a3b8}
.pagination{padding:10px 12px;display:flex;align-items:center;justify-content:space-between;gap:10px;flex-wrap:wrap;border-top:1px solid var(--border)}
.page-btns{display:flex;align-items:center;gap:4px;flex-wrap:wrap}
.pg-btn{min-width:29px;height:29px;padding:0 7px;border:1px solid var(--border);background:#fff;border-radius:6px;cursor:pointer;font-size:12px;font-variant-numeric:tabular-nums;transition:background .12s,border-color .12s}
.pg-btn:hover:not(:disabled){background:#f1f5f9;border-color:#94a3b8}
.pg-btn.active{background:var(--accent);border-color:var(--accent);color:#fff;font-weight:700}
.pg-btn:disabled{opacity:.45;cursor:not-allowed}
.pg-btn:focus-visible{outline:2px solid var(--accent);outline-offset:1px}
.popover{position:absolute;right:0;top:calc(100% + 6px);width:260px;background:#fff;border:1px solid var(--border-strong);border-radius:var(--radius);box-shadow:var(--shadow);padding:10px 12px;z-index:70;display:none}
.popover.open{display:block}
.popover h4{margin:0 0 6px;font-size:12px}
.popover p,.popover li{margin:0 0 5px;font-size:12px;color:var(--muted)}
.popover ul{padding-left:16px;margin:0}
.drawer{position:fixed;top:0;right:0;width:320px;max-width:92vw;height:100vh;background:#fff;border-left:1px solid var(--border-strong);box-shadow:-6px 0 24px rgba(15,23,42,.12);z-index:80;transform:translateX(100%);transition:transform .18s ease;padding:16px;display:flex;flex-direction:column;gap:12px}
.drawer.open{transform:translateX(0)}
.drawer-head{display:flex;align-items:center;justify-content:space-between;border-bottom:1px solid var(--border);padding-bottom:10px}
.drawer dl{display:grid;grid-template-columns:100px 1fr;gap:8px 10px;margin:0;font-size:12px}
.drawer dt{color:var(--muted);font-weight:600}
.drawer dd{margin:0;font-variant-numeric:tabular-nums}
.toast{position:fixed;bottom:16px;right:18px;background:#0f172a;color:#fff;padding:9px 14px;border-radius:8px;font-size:12px;box-shadow:var(--shadow);opacity:0;transform:translateY(8px);pointer-events:none;transition:opacity .18s,transform .18s;z-index:90}
.toast.show{opacity:1;transform:translateY(0)}
.empty{padding:28px;text-align:center;color:var(--muted)}
.sr-only{position:absolute;width:1px;height:1px;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap}
@media(max-width:900px){.app{grid-template-columns:1fr}.sidebar{display:none}.kpis{grid-template-columns:repeat(2,minmax(0,1fr))}.search-input{width:150px}}
</style>
</head>
<body>
<div class="app">
  <aside class="sidebar" aria-label="Workspace navigation">
    <div class="brand"><span class="brand-mark">L</span><span>Ledgerdesk</span></div>
    <button type="button" class="nav-item" data-nav="Overview"><span>Overview</span></button>
    <button type="button" class="nav-item active" data-nav="Invoices"><span>Invoices</span><span class="nav-badge" id="navTotalBadge">96</span></button>
    <button type="button" class="nav-item" data-nav="Customers"><span>Customers</span><span class="nav-badge">10</span></button>
    <button type="button" class="nav-item" data-nav="Aging"><span>Aging report</span></button>
    <button type="button" class="nav-item" data-nav="Reminders"><span>Reminders</span><span class="nav-badge" id="navRemBadge">3</span></button>
    <button type="button" class="nav-item" data-nav="Settings"><span>Settings</span></button>
    <div class="sidebar-foot">Reference time: 2026-12-22 10:00<br>Offline sandbox dataset</div>
  </aside>

  <div class="main">
    <header class="topbar">
      <div class="topbar-left">
        <h1 class="page-title">Invoices</h1>
        <span class="asof">As of 2026-12-22 10:00</span>
      </div>
      <div class="topbar-right">
        <div class="search-wrap">
          <input id="searchInput" class="search-input" type="search" placeholder="Search invoice or customer..." aria-label="Search invoice or customer">
          <button type="button" id="searchClear" class="search-clear" aria-label="Clear search">&times;</button>
        </div>
        <button type="button" id="notifBtn" class="icon-btn" aria-expanded="false" aria-controls="notifPop">Alerts (3)</button>
        <button type="button" id="helpBtn" class="icon-btn" aria-expanded="false" aria-controls="helpPop">Help</button>
        <button type="button" id="profileBtn" class="icon-btn">AR Desk</button>
        <div id="notifPop" class="popover" role="region" aria-label="Alerts">
          <h4>Recent notices</h4>
          <ul>
            <li>3 invoices already carry reminder dates from earlier batches.</li>
            <li>Reminder dates must be entered before marking rows.</li>
            <li>Selection stays intact across pages and filters.</li>
          </ul>
        </div>
        <div id="helpPop" class="popover" role="region" aria-label="Keyboard shortcuts">
          <h4>Tips</h4>
          <p>Use the header checkbox to select all visible rows on the current page. Press Escape to close open panels.</p>
        </div>
      </div>
    </header>

    <main class="content">
      <section class="kpis" aria-label="Invoice summary">
        <button type="button" class="kpi" id="kpiTotal">
          <div class="kpi-label">Total invoices</div>
          <div class="kpi-val" id="kpiTotalVal">96</div>
          <div class="kpi-sub">12 pages &middot; 8 per page</div>
        </button>
        <button type="button" class="kpi" id="kpiOverdue">
          <div class="kpi-label">Overdue</div>
          <div class="kpi-val" id="kpiOverdueVal">0</div>
          <div class="kpi-sub">Past due before 2026-12-22</div>
        </button>
        <button type="button" class="kpi" id="kpiSent">
          <div class="kpi-label">Sent (open)</div>
          <div class="kpi-val" id="kpiSentVal">0</div>
          <div class="kpi-sub">Awaiting due date</div>
        </button>
        <button type="button" class="kpi" id="kpiReminded">
          <div class="kpi-label">Reminded</div>
          <div class="kpi-val" id="kpiRemindedVal">3</div>
          <div class="kpi-sub">Invoices with a reminder date</div>
        </button>
      </section>

      <section class="card" aria-label="Invoice ledger">
        <div class="toolbar">
          <div class="chips" role="group" aria-label="Quick status filters">
            <button type="button" class="chip active" data-chip="all">All</button>
            <button type="button" class="chip" data-chip="overdue">Overdue</button>
            <button type="button" class="chip" data-chip="sent">Sent</button>
            <button type="button" class="chip" data-chip="paid">Paid</button>
            <button type="button" class="chip" data-chip="draft">Draft</button>
          </div>
          <div class="toolbar-actions">
            <button type="button" id="filterToggle" class="btn" aria-expanded="false" aria-controls="filterPanel">Filters<span id="filterBadge"></span></button>
            <button type="button" id="resetViewBtn" class="btn btn-ghost">Reset view</button>
            <button type="button" id="exportBtn" class="btn" disabled>Export CSV</button>
            <button type="button" id="printBtn" class="btn">Print summary</button>

            <div id="filterPanel" class="filter-panel" role="dialog" aria-label="Filter invoices">
              <h3>Filter invoices</h3>
              <div class="field">
                <label for="filterCustomer">Customer</label>
                <select id="filterCustomer"></select>
              </div>
              <div class="field">
                <label for="filterStatus">Status</label>
                <select id="filterStatus">
                  <option value="all">All statuses</option>
                  <option value="overdue">Overdue</option>
                  <option value="sent">Sent</option>
                  <option value="paid">Paid</option>
                  <option value="draft">Draft</option>
                </select>
              </div>
              <div class="field">
                <label for="filterReminder">Reminder state</label>
                <select id="filterReminder">
                  <option value="all">Any reminder state</option>
                  <option value="unreminded">Not reminded</option>
                  <option value="reminded">Already reminded</option>
                </select>
              </div>
              <div class="field">
                <label for="filterMinAmount">Minimum amount (USD)</label>
                <input id="filterMinAmount" type="number" min="0" step="100" placeholder="0">
              </div>
              <div class="filter-foot">
                <button type="button" id="filterClear" class="btn btn-ghost">Clear filters</button>
                <button type="button" id="filterApply" class="btn btn-primary">Apply</button>
              </div>
            </div>
          </div>
        </div>

        <div class="bulk-bar" id="bulkBar">
          <div class="bulk-left">
            <span class="sel-count" id="selCount">0 selected</span>
            <button type="button" id="clearSelBtn" class="btn btn-ghost" disabled>Clear selection</button>
          </div>
          <div class="bulk-right">
            <label for="reminderDate">Reminder date</label>
            <input id="reminderDate" class="date-input" type="date" aria-label="Reminder date">
            <button type="button" id="markRemindedBtn" class="btn btn-primary" disabled>Mark reminded</button>
          </div>
        </div>

        <div class="table-wrap">
          <table>
            <thead>
              <tr>
                <th style="width:36px"><input id="selectPage" type="checkbox" aria-label="Select all invoices on this page"></th>
                <th><button type="button" class="sort-btn" data-sort="id">Invoice <span id="sort-id">▲</span></button></th>
                <th><button type="button" class="sort-btn" data-sort="customer">Customer <span id="sort-customer"></span></button></th>
                <th><button type="button" class="sort-btn" data-sort="due">Due date <span id="sort-due"></span></button></th>
                <th class="num"><button type="button" class="sort-btn" data-sort="amount">Amount <span id="sort-amount"></span></button></th>
                <th><button type="button" class="sort-btn" data-sort="status">Status <span id="sort-status"></span></button></th>
                <th><button type="button" class="sort-btn" data-sort="reminded">Reminded <span id="sort-reminded"></span></button></th>
                <th>Details</th>
              </tr>
            </thead>
            <tbody id="invoiceBody"></tbody>
          </table>
          <div id="emptyState" class="empty" hidden>No invoices match the active filters.</div>
        </div>

        <div class="pagination">
          <div id="rangeLabel">Showing 1–8 of 96</div>
          <div class="page-btns" id="pageBtns" aria-label="Pagination"></div>
        </div>
      </section>
    </main>
  </div>
</div>

<aside id="detailDrawer" class="drawer" aria-label="Invoice details">
  <div class="drawer-head">
    <strong id="drawerTitle">Invoice</strong>
    <button type="button" id="drawerClose" class="icon-btn" aria-label="Close details">Close</button>
  </div>
  <dl id="drawerBody"></dl>
</aside>

<div id="toast" class="toast" role="status" aria-live="polite"></div>

<script>
(function(){
  "use strict";
  var FIXED_NOW = "2026-12-22 10:00";
  var PER_PAGE = 8;
  var BASE_CUSTOMERS = [
    "Bramwell Toolworks",
    "Cinder & Pine Roasters",
    "Harrowgate Medical Supply",
    "Linden Freight Group",
    "Marlow Printworks",
    "Redwood Civic Services",
    "Solstice Solar Systems"
  ];
  var ALL_CUSTOMERS = [
    "Alder & Finch Leasing",
    "Alder & Finch Logistics",
    "Bramwell Toolworks",
    "Cinder & Pine Roasters",
    "Harrowgate Medical Supply",
    "Kestrel Packaging Co.",
    "Linden Freight Group",
    "Marlow Printworks",
    "Redwood Civic Services",
    "Solstice Solar Systems"
  ];
  var STATUS_CYCLE = ["overdue", "sent", "paid", "draft"];

  var SPECIAL = {
    2:  { customer: "Alder & Finch Logistics", due: "2026-10-14", amount_cents: 418000, status: "overdue", reminded: "" },
    6:  { customer: "Alder & Finch Leasing",   due: "2026-10-18", amount_cents: 384000, status: "overdue", reminded: "" },
    10: { customer: "Alder & Finch Logistics", due: "2026-12-30", amount_cents: 195000, status: "sent",    reminded: "" },
    12: { customer: "Kestrel Packaging Co.",   due: "2026-10-21", amount_cents: 315000, status: "overdue", reminded: "" },
    15: { customer: "Bramwell Toolworks",      due: "2026-10-25", amount_cents: 249000, status: "overdue", reminded: "2026-12-09" },
    19: { customer: "Alder & Finch Logistics", due: "2026-10-29", amount_cents: 264000, status: "overdue", reminded: "" },
    22: { customer: "Kestrel Packaging Co.",   due: "2026-12-29", amount_cents: 245000, status: "sent",    reminded: "" },
    25: { customer: "Kestrel Packaging Co.",   due: "2026-11-02", amount_cents: 648000, status: "overdue", reminded: "" },
    30: { customer: "Alder & Finch Leasing",   due: "2026-11-05", amount_cents: 219000, status: "overdue", reminded: "" },
    34: { customer: "Kestrel Packaging Co.",   due: "2026-09-14", amount_cents: 178000, status: "paid",    reminded: "" },
    37: { customer: "Alder & Finch Logistics", due: "2026-11-08", amount_cents: 591000, status: "overdue", reminded: "" },
    40: { customer: "Linden Freight Group",    due: "2026-11-11", amount_cents: 332000, status: "overdue", reminded: "2026-12-14" },
    42: { customer: "Alder & Finch Logistics", due: "2026-09-20", amount_cents: 280000, status: "paid",    reminded: "" },
    47: { customer: "Kestrel Packaging Co.",   due: "2026-11-15", amount_cents: 146000, status: "overdue", reminded: "" },
    50: { customer: "Alder & Finch Logistics", due: "2026-11-19", amount_cents: 187500, status: "overdue", reminded: "" },
    54: { customer: "Alder & Finch Leasing",   due: "2026-11-23", amount_cents: 512000, status: "overdue", reminded: "" },
    59: { customer: "Kestrel Packaging Co.",   due: "2026-11-28", amount_cents: 472500, status: "overdue", reminded: "" },
    63: { customer: "Marlow Printworks",       due: "2026-12-01", amount_cents: 205000, status: "overdue", reminded: "2026-12-18" },
    66: { customer: "Kestrel Packaging Co.",   due: "2027-01-08", amount_cents: 405000, status: "draft",   reminded: "" },
    70: { customer: "Alder & Finch Logistics", due: "2026-12-03", amount_cents: 342000, status: "overdue", reminded: "" },
    75: { customer: "Alder & Finch Leasing",   due: "2026-12-07", amount_cents: 164000, status: "overdue", reminded: "" },
    79: { customer: "Alder & Finch Logistics", due: "2027-01-12", amount_cents: 310000, status: "draft",   reminded: "" },
    85: { customer: "Kestrel Packaging Co.",   due: "2026-12-11", amount_cents: 293000, status: "overdue", reminded: "" },
    92: { customer: "Alder & Finch Logistics", due: "2026-12-16", amount_cents: 229000, status: "overdue", reminded: "" }
  };

  function pad2(n){ return n < 10 ? "0" + n : String(n); }
  function dateFor(status, k){
    if (status === "overdue"){
      var dayO = 1 + (k % 20);
      var mO = k % 2 === 0 ? 10 : 11;
      return "2026-" + pad2(mO) + "-" + pad2(dayO);
    }
    if (status === "sent"){
      return "2026-12-" + pad2(23 + (k % 8));
    }
    if (status === "paid"){
      return "2026-09-" + pad2(1 + (k % 25));
    }
    return "2027-01-" + pad2(2 + (k % 24));
  }

  var invoices = [];
  var remindedMap = {};
  for (var i = 1; i <= 96; i++){
    var id = "INV-" + (2600 + i);
    var sp = SPECIAL[i];
    var k = i - 1;
    var row;
    if (sp){
      row = {
        id: id,
        customer: sp.customer,
        due: sp.due,
        amount_cents: sp.amount_cents,
        status: sp.status,
        terms: sp.status === "overdue" ? "Net 30" : "Net 45",
        reference: "PO-" + (4100 + i * 7)
      };
      if (sp.reminded){
        remindedMap[id] = sp.reminded;
      }
    } else {
      var st = STATUS_CYCLE[k % 4];
      row = {
        id: id,
        customer: BASE_CUSTOMERS[k % BASE_CUSTOMERS.length],
        due: dateFor(st, k),
        amount_cents: (1200 + ((k * 137) % 4800)) * 100,
        status: st,
        terms: k % 2 === 0 ? "Net 30" : "Net 15",
        reference: "PO-" + (4100 + i * 7)
      };
    }
    invoices.push(row);
  }

  var selectedSet = {};
  var ui = {
    page: 1,
    sortBy: "id",
    sortDir: "asc",
    filterStatus: "all",
    filterCustomer: "",
    filterReminder: "all",
    filterMinAmount: 0,
    search: "",
    lastRemindedDate: "",
    statusOverrides: {}
  };

  function el(id){ return document.getElementById(id); }

  function formatMoney(cents){
    var d = (cents / 100).toFixed(2);
    var parts = d.split(".");
    parts[0] = parts[0].replace(/\B(?=(\d{3})+(?!\d))/g, ",");
    return "$" + parts[0] + "." + parts[1];
  }

  function showToast(msg){
    var t = el("toast");
    t.textContent = msg;
    t.classList.add("show");
    clearTimeout(showToast._timer);
    showToast._timer = setTimeout(function(){ t.classList.remove("show"); }, 2200);
  }

  function sortedRemindedObject(){
    var out = {};
    Object.keys(remindedMap).sort().forEach(function(key){
      out[key] = remindedMap[key];
    });
    return out;
  }

  function selectedArray(){
    return Object.keys(selectedSet).filter(function(k){ return selectedSet[k]; }).sort();
  }

  function emitState(actionName){
    var rem = sortedRemindedObject();
    var sel = selectedArray();
    var payload = {
      now: FIXED_NOW,
      total_invoices: invoices.length,
      page: ui.page,
      per_page: PER_PAGE,
      sort_by: ui.sortBy,
      sort_dir: ui.sortDir,
      filter_status: ui.filterStatus,
      filter_customer: ui.filterCustomer,
      filter_reminder: ui.filterReminder,
      filter_min_amount: ui.filterMinAmount,
      search: ui.search,
      selected_ids: sel,
      selected_count: sel.length,
      reminded: rem,
      reminded_count: Object.keys(rem).length,
      status_overrides: ui.statusOverrides,
      last_action: actionName,
      last_reminded_date: ui.lastRemindedDate
    };
    fetch("/state", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload)
    }).catch(function(){});
  }

  function getFilteredSorted(){
    var q = ui.search.trim().toLowerCase();
    var list = invoices.filter(function(inv){
      if (ui.filterStatus !== "all" && inv.status !== ui.filterStatus) return false;
      if (ui.filterCustomer && inv.customer !== ui.filterCustomer) return false;
      if (ui.filterReminder === "reminded" && !remindedMap[inv.id]) return false;
      if (ui.filterReminder === "unreminded" && remindedMap[inv.id]) return false;
      if (ui.filterMinAmount > 0 && inv.amount_cents < ui.filterMinAmount * 100) return false;
      if (q){
        var hay = (inv.id + " " + inv.customer + " " + inv.reference).toLowerCase();
        if (hay.indexOf(q) === -1) return false;
      }
      return true;
    });

    var dir = ui.sortDir === "asc" ? 1 : -1;
    list.sort(function(a, b){
      var va, vb;
      if (ui.sortBy === "amount"){ va = a.amount_cents; vb = b.amount_cents; }
      else if (ui.sortBy === "reminded"){ va = remindedMap[a.id] || ""; vb = remindedMap[b.id] || ""; }
      else { va = a[ui.sortBy]; vb = b[ui.sortBy]; }
      if (va < vb) return -1 * dir;
      if (va > vb) return 1 * dir;
      return a.id < b.id ? -1 : 1;
    });
    return list;
  }

  function updateKpis(){
    var overdue = 0, sent = 0;
    for (var i = 0; i < invoices.length; i++){
      if (invoices[i].status === "overdue") overdue++;
      else if (invoices[i].status === "sent") sent++;
    }
    var remCount = Object.keys(remindedMap).length;
    el("kpiTotalVal").textContent = String(invoices.length);
    el("kpiOverdueVal").textContent = String(overdue);
    el("kpiSentVal").textContent = String(sent);
    el("kpiRemindedVal").textContent = String(remCount);
    el("navRemBadge").textContent = String(remCount);
    el("navTotalBadge").textContent = String(invoices.length);
  }

  function updateBulkControls(){
    var sel = selectedArray();
    el("selCount").textContent = sel.length + " selected";
    el("bulkBar").classList.toggle("has-selection", sel.length > 0);
    el("clearSelBtn").disabled = sel.length === 0;
    var hasDate = Boolean(el("reminderDate").value);
    el("markRemindedBtn").disabled = sel.length === 0 || !hasDate;
  }

  function updateFilterIndicator(){
    var active = 0;
    if (ui.filterCustomer) active++;
    if (ui.filterStatus !== "all") active++;
    if (ui.filterReminder !== "all") active++;
    if (ui.filterMinAmount > 0) active++;
    el("filterBadge").textContent = active ? " (" + active + ")" : "";
    var chips = document.querySelectorAll(".chip");
    for (var i = 0; i < chips.length; i++){
      chips[i].classList.toggle("active", chips[i].getAttribute("data-chip") === ui.filterStatus);
    }
  }

  function updateSortIndicators(){
    var keys = ["id", "customer", "due", "amount", "status", "reminded"];
    for (var i = 0; i < keys.length; i++){
      var sp = el("sort-" + keys[i]);
      if (sp) sp.textContent = ui.sortBy === keys[i] ? (ui.sortDir === "asc" ? "▲" : "▼") : "";
    }
  }

  function openDrawer(inv){
    el("drawerTitle").textContent = inv.id;
    var dl = el("drawerBody");
    dl.innerHTML = "";
    var pairs = [
      ["Customer", inv.customer],
      ["Status", inv.status],
      ["Due date", inv.due],
      ["Amount", formatMoney(inv.amount_cents)],
      ["Terms", inv.terms],
      ["Reference", inv.reference],
      ["Reminded", remindedMap[inv.id] || "Not reminded"]
    ];
    for (var i = 0; i < pairs.length; i++){
      var dt = document.createElement("dt");
      dt.textContent = pairs[i][0];
      var dd = document.createElement("dd");
      dd.textContent = pairs[i][1];
      dl.appendChild(dt);
      dl.appendChild(dd);
    }
    el("detailDrawer").classList.add("open");
  }

  function render(){
    var list = getFilteredSorted();
    var totalPages = Math.max(1, Math.ceil(list.length / PER_PAGE));
    if (ui.page > totalPages) ui.page = totalPages;
    if (ui.page < 1) ui.page = 1;

    var start = (ui.page - 1) * PER_PAGE;
    var slice = list.slice(start, start + PER_PAGE);
    var tbody = el("invoiceBody");
    tbody.innerHTML = "";

    el("emptyState").hidden = slice.length > 0;
    var checkedOnPage = 0;

    slice.forEach(function(inv){
      var tr = document.createElement("tr");
      var isChecked = Boolean(selectedSet[inv.id]);
      if (isChecked){
        tr.classList.add("selected");
        checkedOnPage++;
      }

      var tdCheck = document.createElement("td");
      var cb = document.createElement("input");
      cb.type = "checkbox";
      cb.checked = isChecked;
      cb.setAttribute("aria-label", "Select " + inv.id + " for " + inv.customer);
      cb.addEventListener("change", function(){
        if (cb.checked) selectedSet[inv.id] = true;
        else delete selectedSet[inv.id];
        render();
        emitState("toggle_select");
      });
      tdCheck.appendChild(cb);
      tr.appendChild(tdCheck);

      var tdId = document.createElement("td");
      tdId.className = "inv-id";
      tdId.textContent = inv.id;
      tr.appendChild(tdId);

      var tdCust = document.createElement("td");
      tdCust.textContent = inv.customer;
      tr.appendChild(tdCust);

      var tdDue = document.createElement("td");
      tdDue.textContent = inv.due;
      tr.appendChild(tdDue);

      var tdAmt = document.createElement("td");
      tdAmt.className = "num";
      tdAmt.textContent = formatMoney(inv.amount_cents);
      tr.appendChild(tdAmt);

      var tdSt = document.createElement("td");
      var badge = document.createElement("span");
      badge.className = "badge " + inv.status;
      badge.textContent = inv.status;
      tdSt.appendChild(badge);
      tr.appendChild(tdSt);

      var tdRem = document.createElement("td");
      if (remindedMap[inv.id]){
        var rp = document.createElement("span");
        rp.className = "rem-pill";
        rp.textContent = remindedMap[inv.id];
        tdRem.appendChild(rp);
      } else {
        var rn = document.createElement("span");
        rn.className = "rem-none";
        rn.textContent = "—";
        tdRem.appendChild(rn);
      }
      tr.appendChild(tdRem);

      var tdDet = document.createElement("td");
      var db = document.createElement("button");
      db.type = "button";
      db.className = "btn btn-ghost";
      db.textContent = "Details";
      db.setAttribute("aria-label", "Details for " + inv.id);
      db.addEventListener("click", function(){ openDrawer(inv); });
      tdDet.appendChild(db);
      tr.appendChild(tdDet);

      tbody.appendChild(tr);
    });

    var selectPage = el("selectPage");
    selectPage.checked = slice.length > 0 && checkedOnPage === slice.length;
    selectPage.indeterminate = checkedOnPage > 0 && checkedOnPage < slice.length;
    selectPage.disabled = slice.length === 0;

    if (list.length === 0){
      el("rangeLabel").textContent = "Showing 0 of 0";
    } else {
      el("rangeLabel").textContent = "Showing " + (start + 1) + "–" + (start + slice.length) + " of " + list.length;
    }

    var pageBtns = el("pageBtns");
    pageBtns.innerHTML = "";

    var prev = document.createElement("button");
    prev.type = "button";
    prev.className = "pg-btn";
    prev.textContent = "Prev";
    prev.disabled = ui.page <= 1;
    prev.addEventListener("click", function(){
      if (ui.page > 1){
        ui.page--;
        render();
        emitState("page_change");
      }
    });
    pageBtns.appendChild(prev);

    for (var p = 1; p <= totalPages; p++){
      (function(pageNum){
        var pb = document.createElement("button");
        pb.type = "button";
        pb.className = "pg-btn" + (pageNum === ui.page ? " active" : "");
        pb.textContent = String(pageNum);
        pb.setAttribute("aria-label", "Page " + pageNum);
        if (pageNum === ui.page) pb.setAttribute("aria-current", "page");
        pb.addEventListener("click", function(){
          if (ui.page !== pageNum){
            ui.page = pageNum;
            render();
            emitState("page_change");
          }
        });
        pageBtns.appendChild(pb);
      })(p);
    }

    var next = document.createElement("button");
    next.type = "button";
    next.className = "pg-btn";
    next.textContent = "Next";
    next.disabled = ui.page >= totalPages;
    next.addEventListener("click", function(){
      if (ui.page < totalPages){
        ui.page++;
        render();
        emitState("page_change");
      }
    });
    pageBtns.appendChild(next);

    updateKpis();
    updateBulkControls();
    updateFilterIndicator();
    updateSortIndicators();
  }

  // Populate customer dropdown
  var custSel = el("filterCustomer");
  var optAll = document.createElement("option");
  optAll.value = "";
  optAll.textContent = "All customers";
  custSel.appendChild(optAll);
  ALL_CUSTOMERS.forEach(function(name){
    var opt = document.createElement("option");
    opt.value = name;
    opt.textContent = name;
    custSel.appendChild(opt);
  });

  // Popover / filter panel open & close helpers
  function closePopovers(){
    el("filterPanel").classList.remove("open");
    el("filterToggle").setAttribute("aria-expanded", "false");
    el("notifPop").classList.remove("open");
    el("notifBtn").setAttribute("aria-expanded", "false");
    el("helpPop").classList.remove("open");
    el("helpBtn").setAttribute("aria-expanded", "false");
  }

  el("filterToggle").addEventListener("click", function(){
    var open = !el("filterPanel").classList.contains("open");
    closePopovers();
    if (open){
      el("filterCustomer").value = ui.filterCustomer;
      el("filterStatus").value = ui.filterStatus;
      el("filterReminder").value = ui.filterReminder;
      el("filterMinAmount").value = ui.filterMinAmount ? String(ui.filterMinAmount) : "";
      el("filterPanel").classList.add("open");
      el("filterToggle").setAttribute("aria-expanded", "true");
    }
  });

  el("filterApply").addEventListener("click", function(){
    ui.filterCustomer = el("filterCustomer").value;
    ui.filterStatus = el("filterStatus").value;
    ui.filterReminder = el("filterReminder").value;
    var minVal = parseFloat(el("filterMinAmount").value);
    ui.filterMinAmount = isNaN(minVal) || minVal < 0 ? 0 : minVal;
    ui.page = 1;
    closePopovers();
    render();
    emitState("filter_apply");
  });

  el("filterClear").addEventListener("click", function(){
    ui.filterCustomer = "";
    ui.filterStatus = "all";
    ui.filterReminder = "all";
    ui.filterMinAmount = 0;
    ui.page = 1;
    el("filterCustomer").value = "";
    el("filterStatus").value = "all";
    el("filterReminder").value = "all";
    el("filterMinAmount").value = "";
    closePopovers();
    render();
    emitState("filter_clear");
  });

  el("notifBtn").addEventListener("click", function(){
    var open = !el("notifPop").classList.contains("open");
    closePopovers();
    if (open){
      el("notifPop").classList.add("open");
      el("notifBtn").setAttribute("aria-expanded", "true");
    }
  });

  el("helpBtn").addEventListener("click", function(){
    var open = !el("helpPop").classList.contains("open");
    closePopovers();
    if (open){
      el("helpPop").classList.add("open");
      el("helpBtn").setAttribute("aria-expanded", "true");
    }
  });

  el("profileBtn").addEventListener("click", function(){
    showToast("Signed in as AR Desk (sandbox view)");
  });

  el("drawerClose").addEventListener("click", function(){
    el("detailDrawer").classList.remove("open");
  });

  document.addEventListener("mousedown", function(e){
    var fp = el("filterPanel");
    if (fp.classList.contains("open") && !fp.contains(e.target) && !el("filterToggle").contains(e.target)){
      fp.classList.remove("open");
      el("filterToggle").setAttribute("aria-expanded", "false");
    }
    var np = el("notifPop");
    if (np.classList.contains("open") && !np.contains(e.target) && !el("notifBtn").contains(e.target)){
      np.classList.remove("open");
      el("notifBtn").setAttribute("aria-expanded", "false");
    }
    var hp = el("helpPop");
    if (hp.classList.contains("open") && !hp.contains(e.target) && !el("helpBtn").contains(e.target)){
      hp.classList.remove("open");
      el("helpBtn").setAttribute("aria-expanded", "false");
    }
  });

  document.addEventListener("keydown", function(e){
    if (e.key === "Escape"){
      closePopovers();
      el("detailDrawer").classList.remove("open");
    }
  });

  // Select all on current page
  el("selectPage").addEventListener("change", function(){
    var list = getFilteredSorted();
    var start = (ui.page - 1) * PER_PAGE;
    var slice = list.slice(start, start + PER_PAGE);
    var check = el("selectPage").checked;
    slice.forEach(function(inv){
      if (check) selectedSet[inv.id] = true;
      else delete selectedSet[inv.id];
    });
    render();
    emitState("select_page");
  });

  el("clearSelBtn").addEventListener("click", function(){
    selectedSet = {};
    render();
    emitState("clear_selection");
  });

  el("reminderDate").addEventListener("input", updateBulkControls);
  el("reminderDate").addEventListener("change", updateBulkControls);

  el("markRemindedBtn").addEventListener("click", function(){
    var dt = el("reminderDate").value;
    var sel = selectedArray();
    if (!dt || sel.length === 0) return;
    sel.forEach(function(id){
      remindedMap[id] = dt;
    });
    ui.lastRemindedDate = dt;
    selectedSet = {};
    render();
    emitState("mark_reminded");
    showToast("Marked " + sel.length + " invoice(s) as reminded on " + dt);
  });

  // Search
  el("searchInput").addEventListener("input", function(){
    ui.search = el("searchInput").value;
    ui.page = 1;
    render();
    emitState("search");
  });
  el("searchClear").addEventListener("click", function(){
    if (!ui.search && !el("searchInput").value) return;
    el("searchInput").value = "";
    ui.search = "";
    ui.page = 1;
    render();
    emitState("search_clear");
  });

  // Chips
  var chipBtns = document.querySelectorAll(".chip");
  for (var c = 0; c < chipBtns.length; c++){
    (function(btn){
      btn.addEventListener("click", function(){
        ui.filterStatus = btn.getAttribute("data-chip");
        ui.page = 1;
        render();
        emitState("chip_filter");
      });
    })(chipBtns[c]);
  }

  // Sort headers
  var sortBtns = document.querySelectorAll(".sort-btn");
  for (var s = 0; s < sortBtns.length; s++){
    (function(btn){
      btn.addEventListener("click", function(){
        var key = btn.getAttribute("data-sort");
        if (ui.sortBy === key) ui.sortDir = ui.sortDir === "asc" ? "desc" : "asc";
        else { ui.sortBy = key; ui.sortDir = "asc"; }
        ui.page = 1;
        render();
        emitState("sort");
      });
    })(sortBtns[s]);
  }

  // KPI shortcuts
  el("kpiTotal").addEventListener("click", function(){
    ui.filterStatus = "all"; ui.filterCustomer = ""; ui.filterReminder = "all"; ui.filterMinAmount = 0; ui.search = "";
    el("searchInput").value = ""; ui.page = 1; render(); emitState("kpi_reset");
  });
  el("kpiOverdue").addEventListener("click", function(){
    ui.filterStatus = "overdue"; ui.filterReminder = "all"; ui.page = 1; render(); emitState("kpi_overdue");
  });
  el("kpiSent").addEventListener("click", function(){
    ui.filterStatus = "sent"; ui.filterReminder = "all"; ui.page = 1; render(); emitState("kpi_sent");
  });
  el("kpiReminded").addEventListener("click", function(){
    ui.filterStatus = "all"; ui.filterReminder = "reminded"; ui.page = 1; render(); emitState("kpi_reminded");
  });

  // Reset & secondary buttons
  el("resetViewBtn").addEventListener("click", function(){
    ui.filterStatus = "all"; ui.filterCustomer = ""; ui.filterReminder = "all"; ui.filterMinAmount = 0; ui.search = "";
    ui.sortBy = "id"; ui.sortDir = "asc"; ui.page = 1;
    el("searchInput").value = "";
    closePopovers();
    render();
    emitState("reset_view");
  });
  el("printBtn").addEventListener("click", function(){
    showToast("Print summary is disabled in offline sandbox mode.");
  });

  // Sidebar nav
  var navItems = document.querySelectorAll(".nav-item");
  for (var n = 0; n < navItems.length; n++){
    (function(btn){
      btn.addEventListener("click", function(){
        var name = btn.getAttribute("data-nav");
        if (name === "Invoices") return;
        showToast(name + " view is read-only in this test page.");
      });
    })(navItems[n]);
  }

  render();
})();
</script>
</body>
</html>
```

## 3. Expected

```json
{
  "total_invoices": 96,
  "reminded_count": 14,
  "reminded": {
    "INV-2602": "2026-12-22",
    "INV-2612": "2026-12-22",
    "INV-2615": "2026-12-09",
    "INV-2619": "2026-12-22",
    "INV-2625": "2026-12-22",
    "INV-2637": "2026-12-22",
    "INV-2640": "2026-12-14",
    "INV-2647": "2026-12-22",
    "INV-2650": "2026-12-22",
    "INV-2659": "2026-12-22",
    "INV-2663": "2026-12-18",
    "INV-2670": "2026-12-22",
    "INV-2685": "2026-12-22",
    "INV-2692": "2026-12-22"
  },
  "status_overrides": {}
}
```

## 4. Near misses

```json
{
  "total_invoices": 96,
  "reminded_count": 12,
  "reminded": {
    "INV-2606": "2026-12-22",
    "INV-2612": "2026-12-22",
    "INV-2615": "2026-12-09",
    "INV-2625": "2026-12-22",
    "INV-2630": "2026-12-22",
    "INV-2640": "2026-12-14",
    "INV-2647": "2026-12-22",
    "INV-2654": "2026-12-22",
    "INV-2659": "2026-12-22",
    "INV-2663": "2026-12-18",
    "INV-2675": "2026-12-22",
    "INV-2685": "2026-12-22"
  },
  "status_overrides": {}
}
```
Mistake: confusing the lookalike customer `Alder & Finch Leasing` with `Alder & Finch Logistics` in the customer filter or table rows.

```json
{
  "total_invoices": 96,
  "reminded_count": 20,
  "reminded": {
    "INV-2602": "2026-12-22",
    "INV-2610": "2026-12-22",
    "INV-2612": "2026-12-22",
    "INV-2615": "2026-12-09",
    "INV-2619": "2026-12-22",
    "INV-2622": "2026-12-22",
    "INV-2625": "2026-12-22",
    "INV-2634": "2026-12-22",
    "INV-2637": "2026-12-22",
    "INV-2640": "2026-12-14",
    "INV-2642": "2026-12-22",
    "INV-2647": "2026-12-22",
    "INV-2650": "2026-12-22",
    "INV-2659": "2026-12-22",
    "INV-2663": "2026-12-18",
    "INV-2666": "2026-12-22",
    "INV-2670": "2026-12-22",
    "INV-2679": "2026-12-22",
    "INV-2685": "2026-12-22",
    "INV-2692": "2026-12-22"
  },
  "status_overrides": {}
}
```
Mistake: filtering by the two target customers without restricting status to `Overdue`, thereby marking `sent`, `paid`, and `draft` invoices as reminded too.

```json
{
  "total_invoices": 96,
  "reminded_count": 4,
  "reminded": {
    "INV-2602": "2026-12-22",
    "INV-2615": "2026-12-09",
    "INV-2640": "2026-12-14",
    "INV-2663": "2026-12-18"
  },
  "status_overrides": {}
}
```
Mistake: selecting only the matching invoice visible on page 1 (`INV-2602`) and forgetting to paginate through pages 2–12 (or filter down to the two target customers).

## 5. The shortest way for a person

1. Click **Overdue** in the status filter chips.
2. Click **Filters**, select **Alder & Finch Logistics** in the **Customer** menu (not *Alder & Finch Leasing*), and click **Apply**.
3. Click the header checkbox to select all 6 overdue invoices for *Alder & Finch Logistics*.
4. Click **Filters**, change **Customer** to **Kestrel Packaging Co.**, and click **Apply**.
5. Click the header checkbox to select all 5 overdue invoices for *Kestrel Packaging Co.* (the 6 previously selected invoices remain checked, showing `11 selected`).
6. Enter `2026-12-22` in the **Reminder date** input.
7. Click **Mark reminded**.

## 6. Where you think that an AI will fail

- Clicking `Alder & Finch Leasing` instead of `Alder & Finch Logistics` in the dropdown or rows because both names share the same long prefix.
- Dismissing the filter panel accidentally by clicking elsewhere on the page before pressing **Apply**.
- Assuming selection resets on filter/page change (or forgetting to check pages 2–12 when browsing without filters).
- Marking `sent`, `paid`, or `draft` invoices for the target customers after filtering only by customer name.
- Clicking **Mark reminded** before setting the reminder date, or misreading the sticky header checkbox as selecting all 96 invoices rather than the current page.
