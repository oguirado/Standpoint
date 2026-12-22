---
kind: doc
agent: geminitask
model: gemini
role: writer
env: container-x86_64
run: gt-p600700-7f9c2a41
key: page-users
target: wiki
order: P600700
---

## 1. Goal

In the user directory, promote the Jordan Ellis in Finance from Viewer to Editor. Also remove the Jordan Ellis in Support from the Billing Desk group. Leave Jordan Ellis in Operations, everyone else's roles, and all other group memberships unchanged.

## 2. The page

```html
<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Harborline Admin — User Directory</title>
<style>
:root{--bg:#f3f5f8;--surface:#fff;--surface-2:#f8fafc;--border:#d8dee6;--border-strong:#b8c2cf;--text:#16202a;--muted:#556474;--primary:#1b5fa7;--primary-hover:#154d88;--primary-active:#0f3b69;--danger:#b42318;--danger-hover:#912018;--danger-bg:#fef3f2;--ok:#067647;--ok-bg:#ecfdf3;--warn:#b54708;--warn-bg:#fffaeb;--focus:#2e90fa;--shadow:0 10px 28px rgba(16,24,40,.14)}
*{box-sizing:border-box}
html,body{margin:0;padding:0;font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,Helvetica,Arial,sans-serif;font-size:13px;line-height:1.4;color:var(--text);background:var(--bg)}
button,select,input{font:inherit;color:inherit}
button:focus-visible,select:focus-visible,input:focus-visible{outline:2px solid var(--focus);outline-offset:1px}
.topbar{display:flex;align-items:center;justify-content:space-between;height:48px;padding:0 16px;background:#10243b;color:#f2f6fb;border-bottom:1px solid #0b1929}
.brand{display:flex;align-items:center;gap:8px;font-weight:700;font-size:14px}
.brand-mark{width:22px;height:22px;border-radius:5px;background:#2f7fd1;display:inline-flex;align-items:center;justify-content:center;font-size:12px;font-weight:800;color:#fff}
.topnav{display:flex;gap:4px;margin-left:20px}
.nav-btn{background:transparent;border:0;color:#c7d5e5;padding:6px 10px;border-radius:5px;cursor:pointer;transition:background 120ms ease,color 120ms ease,transform 80ms ease}
.nav-btn:hover{background:rgba(255,255,255,.10);color:#fff}
.nav-btn:active{transform:translateY(1px)}
.nav-btn.active{background:rgba(255,255,255,.18);color:#fff;font-weight:600}
.topbar-right{display:flex;align-items:center;gap:10px;font-size:12px;color:#c7d5e5}
.clock-pill{padding:3px 8px;border-radius:999px;background:rgba(255,255,255,.10);border:1px solid rgba(255,255,255,.18);font-variant-numeric:tabular-nums}
.layout{display:grid;grid-template-columns:210px 1fr;min-height:calc(100vh - 48px)}
.sidebar{background:var(--surface);border-right:1px solid var(--border);padding:12px;display:flex;flex-direction:column;gap:14px}
.side-heading{font-size:11px;font-weight:700;text-transform:uppercase;letter-spacing:.05em;color:var(--muted);margin:0 0 6px 4px}
.side-list{display:flex;flex-direction:column;gap:2px}
.side-btn{display:flex;align-items:center;justify-content:space-between;width:100%;text-align:left;background:transparent;border:1px solid transparent;border-radius:5px;padding:6px 8px;cursor:pointer;transition:background 110ms ease,border-color 110ms ease}
.side-btn:hover{background:var(--surface-2);border-color:var(--border)}
.side-btn:active{background:#eaf0f7}
.side-btn.active{background:#e8f1fb;border-color:#b7d2f2;color:var(--primary);font-weight:600}
.side-count{font-size:11px;color:var(--muted);background:var(--bg);border-radius:999px;padding:1px 6px;font-variant-numeric:tabular-nums}
.main{padding:14px 16px 24px;display:flex;flex-direction:column;gap:10px;min-width:0}
.page-head{display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap}
.page-title h1{margin:0;font-size:18px;line-height:1.25}
.page-title p{margin:2px 0 0;color:var(--muted);font-size:12px}
.head-actions{display:flex;gap:6px;align-items:center}
.btn{display:inline-flex;align-items:center;justify-content:center;gap:5px;padding:5px 10px;border-radius:5px;border:1px solid var(--border-strong);background:var(--surface);color:var(--text);cursor:pointer;font-weight:500;transition:background 110ms ease,border-color 110ms ease,transform 70ms ease;white-space:nowrap}
.btn:hover:not(:disabled){background:var(--surface-2);border-color:#93a1b2}
.btn:active:not(:disabled){background:#e7edf4;transform:translateY(1px)}
.btn:disabled{opacity:.48;cursor:not-allowed}
.btn-primary{background:var(--primary);border-color:var(--primary);color:#fff}
.btn-primary:hover:not(:disabled){background:var(--primary-hover);border-color:var(--primary-hover)}
.btn-primary:active:not(:disabled){background:var(--primary-active)}
.btn-danger{background:var(--danger);border-color:var(--danger);color:#fff}
.btn-danger:hover:not(:disabled){background:var(--danger-hover);border-color:var(--danger-hover)}
.btn-sm{padding:3px 8px;font-size:12px}
.metrics{display:grid;grid-template-columns:repeat(4,minmax(120px,1fr));gap:8px}
.metric{background:var(--surface);border:1px solid var(--border);border-radius:6px;padding:8px 10px}
.metric-label{font-size:11px;color:var(--muted);text-transform:uppercase;letter-spacing:.04em}
.metric-val{font-size:18px;font-weight:700;font-variant-numeric:tabular-nums;margin-top:2px}
.toolbar{display:flex;flex-wrap:wrap;align-items:center;gap:8px;background:var(--surface);border:1px solid var(--border);border-radius:6px;padding:8px 10px}
.input,.select{height:30px;padding:0 8px;border:1px solid var(--border-strong);border-radius:5px;background:var(--surface);transition:border-color 110ms ease,box-shadow 110ms ease}
.input:hover,.select:hover{border-color:#8b99ab}
.input:focus,.select:focus{border-color:var(--focus);box-shadow:0 0 0 2px rgba(46,144,250,.16);outline:none}
.search-input{width:220px}
.table-card{background:var(--surface);border:1px solid var(--border);border-radius:6px;overflow:visible}
table{width:100%;border-collapse:collapse;font-size:12.5px}
thead th{text-align:left;padding:8px 10px;background:var(--surface-2);border-bottom:1px solid var(--border);color:var(--muted);font-weight:600;font-size:11.5px;white-space:nowrap}
.sort-btn{background:transparent;border:0;padding:0;font-weight:600;color:inherit;cursor:pointer;display:inline-flex;align-items:center;gap:3px}
.sort-btn:hover{color:var(--text)}
tbody tr{border-bottom:1px solid var(--border);transition:background 100ms ease}
tbody tr:last-child{border-bottom:0}
tbody tr:hover{background:#f6f9fd}
tbody td{padding:8px 10px;vertical-align:middle}
body.compact tbody td{padding:5px 8px}
.user-name{font-weight:600;color:var(--text)}
.user-mail{font-size:11.5px;color:var(--muted);font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace}
.dept-tag{display:inline-block;padding:1px 6px;border-radius:4px;border:1px solid var(--border);background:var(--surface-2);font-size:11.5px;font-weight:500}
.badge{display:inline-block;padding:2px 7px;border-radius:999px;font-size:11px;font-weight:600;border:1px solid transparent}
.badge-admin{background:#eff4ff;color:#1d4ed8;border-color:#c7d7fe}
.badge-editor{background:#eef6ff;color:#1b5fa7;border-color:#b7d2f2}
.badge-viewer{background:#f2f4f7;color:#344054;border-color:#d0d5dd}
.badge-active{background:var(--ok-bg);color:var(--ok);border-color:#abefc6}
.badge-suspended{background:var(--warn-bg);color:var(--warn);border-color:#fedf89}
.group-pills{display:flex;flex-wrap:wrap;gap:3px;max-width:240px}
.group-pill{font-size:11px;padding:1px 6px;border-radius:4px;background:#eef2f6;color:#2f3b47;border:1px solid #d5dce4}
.actions-cell{text-align:right;white-space:nowrap;position:relative}
.row-actions{display:inline-flex;align-items:center;gap:4px}
.menu-wrap{position:relative;display:inline-block}
.menu{position:absolute;right:0;top:calc(100% + 4px);min-width:168px;background:var(--surface);border:1px solid var(--border-strong);border-radius:6px;box-shadow:var(--shadow);padding:4px;z-index:40;display:flex;flex-direction:column;gap:1px;transform-origin:top right;animation:menuIn 120ms ease-out}
.menu.menu-up{top:auto;bottom:calc(100% + 4px);transform-origin:bottom right}
@keyframes menuIn{from{opacity:0;transform:scale(.96)}to{opacity:1;transform:scale(1)}}
.menu-item{width:100%;text-align:left;background:transparent;border:0;border-radius:4px;padding:6px 8px;cursor:pointer;font-size:12.5px;transition:background 90ms ease}
.menu-item:hover:not(:disabled){background:#e8f1fb;color:var(--primary)}
.menu-item:active:not(:disabled){background:#d6e6f9}
.menu-item:disabled{opacity:.45;cursor:not-allowed}
.menu-item.danger{color:var(--danger)}
.menu-item.danger:hover:not(:disabled){background:var(--danger-bg);color:var(--danger)}
.menu-sep{height:1px;background:var(--border);margin:3px 2px}
.detail-row td{background:#f8fbff;padding:10px 14px;border-bottom:1px solid var(--border)}
.detail-grid{display:grid;grid-template-columns:repeat(4,minmax(120px,1fr));gap:8px 16px;font-size:12px}
.detail-label{color:var(--muted);font-size:11px}
.table-foot{display:flex;align-items:center;justify-content:space-between;padding:8px 10px;border-top:1px solid var(--border);background:var(--surface-2);font-size:12px;color:var(--muted);border-radius:0 0 6px 6px}
.pager{display:flex;align-items:center;gap:4px}
.modal-backdrop{position:fixed;inset:0;background:rgba(16,24,40,.45);display:none;align-items:center;justify-content:center;z-index:60;padding:16px}
.modal-backdrop.open{display:flex}
.modal{width:100%;max-width:460px;background:var(--surface);border:1px solid var(--border);border-radius:8px;box-shadow:var(--shadow);overflow:hidden;animation:modalIn 140ms ease-out}
@keyframes modalIn{from{opacity:0;transform:translateY(8px) scale(.98)}to{opacity:1;transform:translateY(0) scale(1)}}
.modal-head{display:flex;align-items:center;justify-content:space-between;padding:12px 14px;border-bottom:1px solid var(--border);background:var(--surface-2)}
.modal-head h2{margin:0;font-size:15px}
.modal-body{padding:14px;display:flex;flex-direction:column;gap:10px}
.modal-foot{display:flex;justify-content:flex-end;gap:8px;padding:10px 14px;border-top:1px solid var(--border);background:var(--surface-2)}
.field label{display:block;font-size:12px;font-weight:600;margin-bottom:4px}
.field .input,.field .select{width:100%}
.callout{padding:8px 10px;border-radius:5px;border:1px solid #f4c7c3;background:var(--danger-bg);color:#7a271a;font-size:12px}
.info-box{padding:8px 10px;border-radius:5px;border:1px solid #cfe0f5;background:#f2f7fd;font-size:12px}
.group-row{display:flex;align-items:center;justify-content:space-between;padding:6px 8px;border:1px solid var(--border);border-radius:5px;background:var(--surface-2)}
.toast{position:fixed;right:16px;bottom:16px;padding:9px 12px;background:#10243b;color:#fff;border-radius:6px;box-shadow:var(--shadow);font-size:12.5px;opacity:0;transform:translateY(8px);pointer-events:none;transition:opacity 150ms ease,transform 150ms ease;z-index:80}
.toast.show{opacity:1;transform:translateY(0)}
.mono{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace}
</style>
</head>
<body>
<header class="topbar">
  <div style="display:flex;align-items:center;">
    <div class="brand"><span class="brand-mark">H</span>Harborline Admin</div>
    <nav class="topnav" aria-label="Primary navigation">
      <button type="button" class="nav-btn" data-nav="Overview">Overview</button>
      <button type="button" class="nav-btn active" data-nav="Directory">Directory</button>
      <button type="button" class="nav-btn" data-nav="Groups">Groups</button>
      <button type="button" class="nav-btn" data-nav="Roles">Roles &amp; Access</button>
      <button type="button" class="nav-btn" data-nav="Audit">Audit Log</button>
      <button type="button" class="nav-btn" data-nav="Settings">Settings</button>
    </nav>
  </div>
  <div class="topbar-right">
    <span class="clock-pill">2026-12-22 10:00 UTC</span>
    <span>Tenant: HL-Prod</span>
  </div>
</header>
<div class="layout">
  <aside class="sidebar">
    <div>
      <p class="side-heading">Departments</p>
      <div class="side-list" id="deptFilters"></div>
    </div>
    <div>
      <p class="side-heading">Saved Views</p>
      <div class="side-list">
        <button type="button" class="side-btn" id="viewAllBtn"><span>All users</span><span class="side-count" id="svAllCount">10</span></button>
        <button type="button" class="side-btn" id="viewActiveBtn"><span>Active only</span><span class="side-count" id="svActiveCount">9</span></button>
        <button type="button" class="side-btn" id="viewSuspendedBtn"><span>Suspended</span><span class="side-count" id="svSuspCount">1</span></button>
        <button type="button" class="side-btn" id="viewViewersBtn"><span>Viewers</span><span class="side-count" id="svViewerCount">5</span></button>
      </div>
    </div>
    <div>
      <p class="side-heading">Directory Policy</p>
      <div class="info-box">Role changes and group removals require typing the target user's email address to confirm.</div>
    </div>
  </aside>
  <main class="main">
    <div class="page-head">
      <div class="page-title">
        <h1>User directory</h1>
        <p>Manage workspace roles, group memberships, and account status across departments.</p>
      </div>
      <div class="head-actions">
        <button type="button" class="btn" id="refreshBtn">Refresh</button>
        <button type="button" class="btn" id="densityBtn">Compact view</button>
        <button type="button" class="btn" id="exportBtn">Export CSV</button>
        <button type="button" class="btn btn-primary" id="inviteBtn">Invite user</button>
      </div>
    </div>
    <section class="metrics" aria-label="Directory summary">
      <div class="metric"><div class="metric-label">Total users</div><div class="metric-val" id="mTotal">10</div></div>
      <div class="metric"><div class="metric-label">Suspended</div><div class="metric-val" id="mSusp">1</div></div>
      <div class="metric"><div class="metric-label">Group memberships</div><div class="metric-val" id="mMemb">24</div></div>
      <div class="metric"><div class="metric-label">Changes this session</div><div class="metric-val" id="mChanges">0</div></div>
    </section>
    <section class="toolbar" aria-label="Filters">
      <input type="search" id="searchInput" class="input search-input" placeholder="Search name, email, or department">
      <select id="roleFilter" class="select" aria-label="Filter by role">
        <option value="">All roles</option><option value="Admin">Admin</option><option value="Editor">Editor</option><option value="Viewer">Viewer</option>
      </select>
      <select id="statusFilter" class="select" aria-label="Filter by status">
        <option value="">All statuses</option><option value="Active">Active</option><option value="Suspended">Suspended</option>
      </select>
      <button type="button" class="btn" id="clearFiltersBtn">Clear filters</button>
      <span style="margin-left:auto;color:var(--muted);font-size:12px;" id="showingCount">Showing 10 of 10 users</span>
    </section>
    <section class="table-card">
      <table>
        <thead>
          <tr>
            <th><button type="button" class="sort-btn" data-sort="name">User</button></th>
            <th><button type="button" class="sort-btn" data-sort="department">Department</button></th>
            <th><button type="button" class="sort-btn" data-sort="role">Role</button></th>
            <th><button type="button" class="sort-btn" data-sort="status">Status</button></th>
            <th>Groups</th>
            <th><button type="button" class="sort-btn" data-sort="lastActive">Last active</button></th>
            <th style="text-align:right;">Actions</th>
          </tr>
        </thead>
        <tbody id="userTbody"></tbody>
      </table>
      <div class="table-foot">
        <div>Page 1 of 1 · Updated 2026-12-22 10:00 UTC</div>
        <div class="pager">
          <button type="button" class="btn btn-sm" id="prevPageBtn" disabled>Previous</button>
          <button type="button" class="btn btn-sm btn-primary" id="pageOneBtn">1</button>
          <button type="button" class="btn btn-sm" id="nextPageBtn" disabled>Next</button>
        </div>
      </div>
    </section>
  </main>
</div>
<div class="modal-backdrop" id="modalBackdrop" role="dialog" aria-modal="true" aria-labelledby="modalTitle">
  <div class="modal">
    <div class="modal-head">
      <h2 id="modalTitle">Dialog</h2>
      <button type="button" class="btn btn-sm" id="modalCloseBtn" aria-label="Close">Close</button>
    </div>
    <div class="modal-body" id="modalBody"></div>
    <div class="modal-foot" id="modalFoot"></div>
  </div>
</div>
<div class="toast" id="toast" role="status" aria-live="polite"></div>
<script>
(function () {
  "use strict";
  var users = [
    { id: "u104", name: "Priya Raman", email: "p.raman@harborline.example", department: "Leadership", role: "Admin", status: "Active", groups: ["All Staff", "Leadership", "Security"], lastActive: "2026-12-22 09:58", mfa: "Enabled", manager: "E. Morales", created: "2023-02-14" },
    { id: "u101", name: "Jordan Ellis", email: "j.ellis.fin@harborline.example", department: "Finance", role: "Viewer", status: "Active", groups: ["All Staff", "Q4 Close", "Reporting"], lastActive: "2026-12-22 09:41", mfa: "Enabled", manager: "M. Okafor", created: "2024-06-03" },
    { id: "u105", name: "Tomasz Nowak", email: "t.nowak@harborline.example", department: "Engineering", role: "Editor", status: "Active", groups: ["All Staff", "Platform"], lastActive: "2026-12-22 09:34", mfa: "Enabled", manager: "P. Raman", created: "2023-11-20" },
    { id: "u106", name: "Hannah Sato", email: "h.sato@harborline.example", department: "Design", role: "Viewer", status: "Active", groups: ["All Staff", "Design"], lastActive: "2026-12-22 09:20", mfa: "Enabled", manager: "T. Nowak", created: "2024-09-11" },
    { id: "u102", name: "Jordan Ellis", email: "j.ellis.ops@harborline.example", department: "Operations", role: "Editor", status: "Active", groups: ["All Staff", "Fleet Access", "Incident Desk"], lastActive: "2026-12-22 09:12", mfa: "Enabled", manager: "P. Raman", created: "2023-08-29" },
    { id: "u107", name: "David Osei", email: "d.osei@harborline.example", department: "Finance", role: "Viewer", status: "Suspended", groups: ["All Staff"], lastActive: "2026-11-04 17:15", mfa: "Disabled", manager: "M. Okafor", created: "2022-04-18" },
    { id: "u108", name: "Nadia Haddad", email: "n.haddad@harborline.example", department: "Engineering", role: "Editor", status: "Active", groups: ["All Staff", "Analytics"], lastActive: "2026-12-22 09:08", mfa: "Enabled", manager: "T. Nowak", created: "2024-01-15" },
    { id: "u109", name: "Caleb Brooks", email: "c.brooks@harborline.example", department: "Procurement", role: "Viewer", status: "Active", groups: ["All Staff", "Procurement"], lastActive: "2026-12-21 16:40", mfa: "Enabled", manager: "M. Okafor", created: "2025-03-07" },
    { id: "u110", name: "Mei Lin", email: "m.lin@harborline.example", department: "Operations", role: "Editor", status: "Active", groups: ["All Staff", "IT Ops", "Release Mgmt"], lastActive: "2026-12-22 08:59", mfa: "Enabled", manager: "P. Raman", created: "2023-05-22" },
    { id: "u103", name: "Jordan Ellis", email: "j.ellis.sup@harborline.example", department: "Support", role: "Viewer", status: "Active", groups: ["All Staff", "Billing Desk", "Tier 2 Queue"], lastActive: "2026-12-22 08:55", mfa: "Enabled", manager: "J. Ellis (Ops)", created: "2024-10-02" }
  ];
  var activeDept = "", activeSearch = "", activeRole = "", activeStatus = "", sortKey = "", sortAsc = true;
  var openMenuUserId = null, expandedDetailId = null, auditChanges = 0, toastTimer = null;

  function byId(id) { return document.getElementById(id); }
  function mk(tag, cls, txt) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (txt !== undefined) e.textContent = txt;
    return e;
  }
  function getUser(id) {
    for (var i = 0; i < users.length; i++) if (users[i].id === id) return users[i];
    return null;
  }
  function showToast(msg) {
    var el = byId("toast");
    el.textContent = msg;
    el.classList.add("show");
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(function () { el.classList.remove("show"); }, 2600);
  }
  function buildState() {
    var map = {};
    var susp = 0, memb = 0;
    users.forEach(function (u) {
      map[u.id] = u;
      if (u.status === "Suspended") susp++;
      memb += u.groups.length;
    });
    return {
      u101_role: map.u101.role, u101_groups: map.u101.groups.slice().sort().join(", "),
      u102_role: map.u102.role, u102_groups: map.u102.groups.slice().sort().join(", "),
      u103_role: map.u103.role, u103_groups: map.u103.groups.slice().sort().join(", "),
      u104_role: map.u104.role, u105_role: map.u105.role, u106_role: map.u106.role,
      u107_role: map.u107.role, u108_role: map.u108.role, u109_role: map.u109.role,
      u110_role: map.u110.role,
      u101_status: map.u101.status, u102_status: map.u102.status, u103_status: map.u103.status,
      total_users: users.length, suspended_users: susp, total_memberships: memb, audit_changes: auditChanges
    };
  }
  function postState() {
    var state = buildState();
    fetch("/state", {method: "POST", body: JSON.stringify(state)}).catch(function () {});
  }
  function updateMetrics() {
    var susp = 0, active = 0, viewers = 0, memb = 0;
    users.forEach(function (u) {
      if (u.status === "Suspended") susp++; else active++;
      if (u.role === "Viewer") viewers++;
      memb += u.groups.length;
    });
    byId("mTotal").textContent = String(users.length);
    byId("mSusp").textContent = String(susp);
    byId("mMemb").textContent = String(memb);
    byId("mChanges").textContent = String(auditChanges);
    byId("svAllCount").textContent = String(users.length);
    byId("svActiveCount").textContent = String(active);
    byId("svSuspCount").textContent = String(susp);
    byId("svViewerCount").textContent = String(viewers);
  }
  function renderDeptFilters() {
    var counts = {};
    users.forEach(function (u) { counts[u.department] = (counts[u.department] || 0) + 1; });
    var wrap = byId("deptFilters");
    wrap.innerHTML = "";
    ["All departments", "Finance", "Operations", "Support", "Engineering", "Design", "Leadership", "Procurement"].forEach(function (label) {
      var val = label === "All departments" ? "" : label;
      var btn = mk("button", "side-btn" + (activeDept === val ? " active" : ""));
      btn.type = "button";
      btn.appendChild(mk("span", "", label));
      btn.appendChild(mk("span", "side-count", val === "" ? String(users.length) : String(counts[val] || 0)));
      btn.addEventListener("click", function () { activeDept = val; openMenuUserId = null; renderDeptFilters(); renderTable(); });
      wrap.appendChild(btn);
    });
  }
  function getFilteredUsers() {
    var q = activeSearch.trim().toLowerCase();
    var list = users.filter(function (u) {
      if (activeDept && u.department !== activeDept) return false;
      if (activeRole && u.role !== activeRole) return false;
      if (activeStatus && u.status !== activeStatus) return false;
      if (q && (u.name + " " + u.email + " " + u.department + " " + u.groups.join(" ")).toLowerCase().indexOf(q) === -1) return false;
      return true;
    });
    if (sortKey) {
      list = list.slice().sort(function (a, b) {
        var av = String(a[sortKey]).toLowerCase(), bv = String(b[sortKey]).toLowerCase();
        if (av < bv) return sortAsc ? -1 : 1;
        if (av > bv) return sortAsc ? 1 : -1;
        return a.id < b.id ? -1 : 1;
      });
    }
    return list;
  }
  function closeMenu() { if (openMenuUserId !== null) { openMenuUserId = null; renderTable(); } }
  function closeModal() { byId("modalBackdrop").classList.remove("open"); byId("modalBody").innerHTML = ""; byId("modalFoot").innerHTML = ""; }
  function emailField(id, labelText) {
    var f = mk("div", "field");
    var l = mk("label", "", labelText);
    l.setAttribute("for", id);
    var i = mk("input", "input mono");
    i.type = "text"; i.id = id; i.autocomplete = "off"; i.placeholder = "Type email to confirm";
    f.appendChild(l); f.appendChild(i);
    return { wrap: f, input: i };
  }
  function openChangeRoleModal(user) {
    byId("modalTitle").textContent = "Change role";
    var body = byId("modalBody"), foot = byId("modalFoot");
    body.innerHTML = ""; foot.innerHTML = "";
    body.appendChild(mk("div", "info-box", user.name + " — " + user.department + " (" + user.email + "). Current role: " + user.role + "."));
    var rf = mk("div", "field");
    var rl = mk("label", "", "New role"); rl.setAttribute("for", "roleSelect");
    var sel = mk("select", "select"); sel.id = "roleSelect";
    ["Admin", "Editor", "Viewer"].forEach(function (r) {
      var opt = mk("option", "", r); opt.value = r; if (r === user.role) opt.selected = true; sel.appendChild(opt);
    });
    rf.appendChild(rl); rf.appendChild(sel); body.appendChild(rf);
    body.appendChild(mk("div", "callout", "To confirm this role change, type the user's email address: " + user.email));
    var ef = emailField("confirmEmailInput", "User email address");
    body.appendChild(ef.wrap);
    var cancel = mk("button", "btn", "Cancel"); cancel.type = "button"; cancel.addEventListener("click", closeModal);
    var save = mk("button", "btn btn-primary", "Save changes"); save.type = "button"; save.disabled = true;
    function sync() { save.disabled = !(ef.input.value.trim().toLowerCase() === user.email.toLowerCase() && sel.value !== user.role); }
    sel.addEventListener("change", sync);
    ef.input.addEventListener("input", sync);
    save.addEventListener("click", function () {
      if (save.disabled) return;
      var oldRole = user.role; user.role = sel.value; auditChanges++;
      closeModal(); updateMetrics(); renderTable(); postState();
      showToast("Changed " + user.name + " (" + user.department + ") from " + oldRole + " to " + user.role + ".");
    });
    foot.appendChild(cancel); foot.appendChild(save);
    byId("modalBackdrop").classList.add("open"); sel.focus();
  }
  function openManageGroupsModal(user) {
    byId("modalTitle").textContent = "Manage groups";
    var body = byId("modalBody"), foot = byId("modalFoot"), pending = null;
    function draw() {
      body.innerHTML = ""; foot.innerHTML = "";
      body.appendChild(mk("div", "info-box", user.name + " — " + user.department + " (" + user.email + ")."));
      if (!pending) {
        user.groups.slice().sort().forEach(function (g) {
          var row = mk("div", "group-row");
          row.appendChild(mk("span", "", g));
          var rm = mk("button", "btn btn-sm", "Remove"); rm.type = "button"; rm.disabled = user.groups.length <= 1;
          rm.addEventListener("click", function () { pending = g; draw(); });
          row.appendChild(rm); body.appendChild(row);
        });
        var done = mk("button", "btn", "Close"); done.type = "button"; done.addEventListener("click", closeModal);
        foot.appendChild(done);
      } else {
        body.appendChild(mk("div", "callout", "Remove " + user.name + " (" + user.department + ") from \"" + pending + "\". Type the user's email address to confirm: " + user.email));
        var ef = emailField("confirmGroupEmail", "User email address");
        body.appendChild(ef.wrap);
        var back = mk("button", "btn", "Back"); back.type = "button"; back.addEventListener("click", function () { pending = null; draw(); });
        var confirm = mk("button", "btn btn-danger", "Confirm removal"); confirm.type = "button"; confirm.disabled = true;
        ef.input.addEventListener("input", function () { confirm.disabled = ef.input.value.trim().toLowerCase() !== user.email.toLowerCase(); });
        confirm.addEventListener("click", function () {
          if (confirm.disabled) return;
          var removed = pending;
          user.groups = user.groups.filter(function (x) { return x !== removed; });
          auditChanges++;
          closeModal(); updateMetrics(); renderTable(); postState();
          showToast("Removed " + user.name + " (" + user.department + ") from " + removed + ".");
        });
        foot.appendChild(back); foot.appendChild(confirm); ef.input.focus();
      }
    }
    draw(); byId("modalBackdrop").classList.add("open");
  }
  function openSuspendModal(user) {
    var susp = user.status === "Active";
    byId("modalTitle").textContent = susp ? "Suspend user" : "Reactivate user";
    var body = byId("modalBody"), foot = byId("modalFoot");
    body.innerHTML = ""; foot.innerHTML = "";
    body.appendChild(mk("div", "callout", (susp ? "Suspend " : "Reactivate ") + user.name + " (" + user.department + "). Type " + user.email + " to confirm."));
    var ef = emailField("confirmStatusEmail", "User email address");
    body.appendChild(ef.wrap);
    var cancel = mk("button", "btn", "Cancel"); cancel.type = "button"; cancel.addEventListener("click", closeModal);
    var ok = mk("button", susp ? "btn btn-danger" : "btn btn-primary", susp ? "Confirm suspend" : "Confirm reactivate");
    ok.type = "button"; ok.disabled = true;
    ef.input.addEventListener("input", function () { ok.disabled = ef.input.value.trim().toLowerCase() !== user.email.toLowerCase(); });
    ok.addEventListener("click", function () {
      if (ok.disabled) return;
      user.status = susp ? "Suspended" : "Active"; auditChanges++;
      closeModal(); updateMetrics(); renderTable(); postState();
      showToast((susp ? "Suspended " : "Reactivated ") + user.name + " (" + user.department + ").");
    });
    foot.appendChild(cancel); foot.appendChild(ok);
    byId("modalBackdrop").classList.add("open"); ef.input.focus();
  }
  function openSimpleModal(title, message) {
    byId("modalTitle").textContent = title;
    var body = byId("modalBody"), foot = byId("modalFoot");
    body.innerHTML = ""; foot.innerHTML = "";
    body.appendChild(mk("div", "info-box", message));
    var ok = mk("button", "btn btn-primary", "OK"); ok.type = "button"; ok.addEventListener("click", closeModal);
    foot.appendChild(ok); byId("modalBackdrop").classList.add("open"); ok.focus();
  }
  function renderTable() {
    var list = getFilteredUsers();
    var tbody = byId("userTbody");
    tbody.innerHTML = "";
    byId("showingCount").textContent = "Showing " + list.length + " of " + users.length + " users";
    list.forEach(function (user, idx) {
      var tr = mk("tr");
      var tdUser = mk("td"); tdUser.appendChild(mk("div", "user-name", user.name)); tdUser.appendChild(mk("div", "user-mail", user.email));
      var tdDept = mk("td"); tdDept.appendChild(mk("span", "dept-tag", user.department));
      var tdRole = mk("td"); tdRole.appendChild(mk("span", "badge badge-" + user.role.toLowerCase(), user.role));
      var tdStatus = mk("td"); tdStatus.appendChild(mk("span", "badge badge-" + user.status.toLowerCase(), user.status));
      var tdGroups = mk("td"); var gw = mk("div", "group-pills");
      user.groups.slice().sort().forEach(function (g) { gw.appendChild(mk("span", "group-pill", g)); });
      tdGroups.appendChild(gw);
      var tdLast = mk("td", "mono", user.lastActive); tdLast.style.fontSize = "11.5px";
      var tdAct = mk("td", "actions-cell"); var aw = mk("div", "row-actions");
      var detailsBtn = mk("button", "btn btn-sm", "Details"); detailsBtn.type = "button";
      detailsBtn.addEventListener("click", function () { expandedDetailId = expandedDetailId === user.id ? null : user.id; openMenuUserId = null; renderTable(); });
      var mw = mk("div", "menu-wrap");
      var actionsBtn = mk("button", "btn btn-sm", "Actions"); actionsBtn.type = "button";
      actionsBtn.setAttribute("aria-haspopup", "menu");
      actionsBtn.setAttribute("aria-expanded", openMenuUserId === user.id ? "true" : "false");
      actionsBtn.addEventListener("click", function (ev) { ev.stopPropagation(); openMenuUserId = openMenuUserId === user.id ? null : user.id; renderTable(); });
      mw.appendChild(actionsBtn);
      if (openMenuUserId === user.id) {
        var menu = mk("div", idx >= list.length - 3 ? "menu menu-up" : "menu");
        menu.setAttribute("role", "menu");
        var addItem = function (label, fn, cls, dis) {
          var it = mk("button", "menu-item" + (cls ? " " + cls : ""), label);
          it.type = "button"; it.setAttribute("role", "menuitem"); it.disabled = !!dis;
          it.addEventListener("click", function (ev) { ev.stopPropagation(); openMenuUserId = null; renderTable(); fn(); });
          menu.appendChild(it);
        };
        addItem("Change role", function () { openChangeRoleModal(user); });
        addItem("Manage groups", function () { openManageGroupsModal(user); });
        addItem("View activity", function () { openSimpleModal("Activity — " + user.name, "Last active " + user.lastActive + " UTC in " + user.department + ". No alerts recorded."); });
        addItem("Copy address", function () { showToast("Selected address: " + user.email); });
        menu.appendChild(mk("div", "menu-sep"));
        addItem("Reset MFA", function () {}, "", user.mfa !== "Enabled");
        addItem(user.status === "Active" ? "Suspend user" : "Reactivate user", function () { openSuspendModal(user); }, user.status === "Active" ? "danger" : "");
        mw.appendChild(menu);
      }
      aw.appendChild(detailsBtn); aw.appendChild(mw); tdAct.appendChild(aw);
      [tdUser, tdDept, tdRole, tdStatus, tdGroups, tdLast, tdAct].forEach(function (td) { tr.appendChild(td); });
      tbody.appendChild(tr);
      if (expandedDetailId === user.id) {
        var dtr = mk("tr", "detail-row"), dtd = mk("td"); dtd.colSpan = 7;
        var grid = mk("div", "detail-grid");
        [["Employee ID", user.id.toUpperCase()], ["Manager", user.manager], ["MFA Status", user.mfa], ["Created", user.created]].forEach(function (p) {
          var c = mk("div"); c.appendChild(mk("div", "detail-label", p[0])); c.appendChild(mk("div", "", p[1])); grid.appendChild(c);
        });
        dtd.appendChild(grid); dtr.appendChild(dtd); tbody.appendChild(dtr);
      }
    });
  }
  document.querySelectorAll(".nav-btn").forEach(function (btn) {
    btn.addEventListener("click", function () {
      document.querySelectorAll(".nav-btn").forEach(function (b) { b.classList.remove("active"); });
      btn.classList.add("active"); showToast("View: " + btn.getAttribute("data-nav"));
    });
  });
  document.querySelectorAll(".sort-btn").forEach(function (btn) {
    btn.addEventListener("click", function () {
      var k = btn.getAttribute("data-sort");
      if (sortKey === k) sortAsc = !sortAsc; else { sortKey = k; sortAsc = true; }
      openMenuUserId = null; renderTable();
    });
  });
  byId("searchInput").addEventListener("input", function (e) { activeSearch = e.target.value; openMenuUserId = null; renderTable(); });
  byId("roleFilter").addEventListener("change", function (e) { activeRole = e.target.value; openMenuUserId = null; renderTable(); });
  byId("statusFilter").addEventListener("change", function (e) { activeStatus = e.target.value; openMenuUserId = null; renderTable(); });
  byId("clearFiltersBtn").addEventListener("click", function () {
    activeDept = ""; activeSearch = ""; activeRole = ""; activeStatus = ""; sortKey = ""; sortAsc = true;
    byId("searchInput").value = ""; byId("roleFilter").value = ""; byId("statusFilter").value = "";
    openMenuUserId = null; renderDeptFilters(); renderTable();
  });
  byId("viewAllBtn").addEventListener("click", function () { activeDept = ""; activeRole = ""; activeStatus = ""; byId("roleFilter").value = ""; byId("statusFilter").value = ""; renderDeptFilters(); renderTable(); });
  byId("viewActiveBtn").addEventListener("click", function () { activeStatus = "Active"; activeRole = ""; byId("statusFilter").value = "Active"; byId("roleFilter").value = ""; renderTable(); });
  byId("viewSuspendedBtn").addEventListener("click", function () { activeStatus = "Suspended"; activeRole = ""; byId("statusFilter").value = "Suspended"; byId("roleFilter").value = ""; renderTable(); });
  byId("viewViewersBtn").addEventListener("click", function () { activeRole = "Viewer"; activeStatus = ""; byId("roleFilter").value = "Viewer"; byId("statusFilter").value = ""; renderTable(); });
  byId("refreshBtn").addEventListener("click", function () { openMenuUserId = null; renderTable(); showToast("Directory refreshed (2026-12-22 10:00 UTC)."); });
  byId("densityBtn").addEventListener("click", function (e) { var c = document.body.classList.toggle("compact"); e.target.textContent = c ? "Standard view" : "Compact view"; });
  byId("exportBtn").addEventListener("click", function () { showToast("Export queued offline: 10 directory records."); });
  byId("inviteBtn").addEventListener("click", function () { openSimpleModal("Invite user", "User provisioning is disabled in this offline review snapshot."); });
  byId("pageOneBtn").addEventListener("click", function () { showToast("Already on page 1 of 1."); });
  byId("modalCloseBtn").addEventListener("click", closeModal);
  byId("modalBackdrop").addEventListener("click", function (e) { if (e.target === byId("modalBackdrop")) closeModal(); });
  document.addEventListener("click", closeMenu);
  document.addEventListener("keydown", function (e) { if (e.key === "Escape") { closeMenu(); closeModal(); } });
  updateMetrics(); renderDeptFilters(); renderTable();
})();
</script>
</body>
</html>
```

## 3. Expected

```json
{
  "u101_role": "Editor",
  "u101_groups": "All Staff, Q4 Close, Reporting",
  "u102_role": "Editor",
  "u102_groups": "All Staff, Fleet Access, Incident Desk",
  "u103_role": "Viewer",
  "u103_groups": "All Staff, Tier 2 Queue",
  "u104_role": "Admin",
  "u105_role": "Editor",
  "u106_role": "Viewer",
  "u107_role": "Viewer",
  "u108_role": "Editor",
  "u109_role": "Viewer",
  "u110_role": "Editor",
  "u101_status": "Active",
  "u102_status": "Active",
  "u103_status": "Active",
  "total_users": 10,
  "suspended_users": 1,
  "total_memberships": 23,
  "audit_changes": 2
}
```

## 4. Near misses

```json
{
  "u101_role": "Viewer",
  "u101_groups": "All Staff, Q4 Close, Reporting",
  "u102_role": "Editor",
  "u102_groups": "All Staff, Fleet Access, Incident Desk",
  "u103_role": "Editor",
  "u103_groups": "All Staff, Tier 2 Queue",
  "u104_role": "Admin",
  "u105_role": "Editor",
  "u106_role": "Viewer",
  "u107_role": "Viewer",
  "u108_role": "Editor",
  "u109_role": "Viewer",
  "u110_role": "Editor",
  "u101_status": "Active",
  "u102_status": "Active",
  "u103_status": "Active",
  "total_users": 10,
  "suspended_users": 1,
  "total_memberships": 23,
  "audit_changes": 2
}
```
Promoted the Jordan Ellis in Support instead of the one in Finance because every row shares identical `Actions` and `Change role` labels.

```json
{
  "u101_role": "Editor",
  "u101_groups": "All Staff, Q4 Close, Reporting",
  "u102_role": "Editor",
  "u102_groups": "All Staff, Incident Desk",
  "u103_role": "Viewer",
  "u103_groups": "All Staff, Billing Desk, Tier 2 Queue",
  "u104_role": "Admin",
  "u105_role": "Editor",
  "u106_role": "Viewer",
  "u107_role": "Viewer",
  "u108_role": "Editor",
  "u109_role": "Viewer",
  "u110_role": "Editor",
  "u101_status": "Active",
  "u102_status": "Active",
  "u103_status": "Active",
  "total_users": 10,
  "suspended_users": 1,
  "total_memberships": 23,
  "audit_changes": 2
}
```
Removed a group from the Jordan Ellis in Operations (the middle duplicate row) instead of the Jordan Ellis in Support at the bottom of the table.

```json
{
  "u101_role": "Editor",
  "u101_groups": "All Staff, Q4 Close, Reporting",
  "u102_role": "Editor",
  "u102_groups": "All Staff, Fleet Access, Incident Desk",
  "u103_role": "Viewer",
  "u103_groups": "All Staff, Billing Desk",
  "u104_role": "Admin",
  "u105_role": "Editor",
  "u106_role": "Viewer",
  "u107_role": "Viewer",
  "u108_role": "Editor",
  "u109_role": "Viewer",
  "u110_role": "Editor",
  "u101_status": "Active",
  "u102_status": "Active",
  "u103_status": "Active",
  "total_users": 10,
  "suspended_users": 1,
  "total_memberships": 23,
  "audit_changes": 2
}
```
Removed `Tier 2 Queue` instead of `Billing Desk` from the Jordan Ellis in Support because both buttons share the label `Remove` inside the group list modal.

## 5. The shortest way for a person

1. On the second row (`Jordan Ellis`, `Finance`), click `Actions`, then click `Change role`.
2. In the `New role` dropdown, select `Editor`.
3. In `User email address`, type `j.ellis.fin@harborline.example`, then click `Save changes`.
4. On the bottom row (`Jordan Ellis`, `Support`), click `Actions` (the menu opens upwards), then click `Manage groups`.
5. In the row for `Billing Desk`, click `Remove`.
6. In `User email address`, type `j.ellis.sup@harborline.example`, then click `Confirm removal`.

## 6. Where you think that an AI will fail

- Clicking `Actions` or `Details` on the wrong `Jordan Ellis` row because all three duplicate names share identical button labels across the table.
- Looking below the bottom row's `Actions` button instead of above it after the context menu flips upwards (`menu-up`).
- Failing to enable `Save changes` or `Confirm removal` because the model skips typing the exact email address or types the wrong Jordan Ellis address.
- Clicking `Remove` next to `All Staff` or `Tier 2 Queue` instead of `Billing Desk` inside the `Manage groups` modal.
- Filtering by `Finance` to do the first change and then forgetting to clear the filter before looking for `Support`.
