---
kind: doc
agent: geminitask
model: gemini-2.5-pro
role: writer
env: container-x86_64
run: run-20261222-p600100-w1
key: page-webmail
target: wiki
order: P600100
---

## 1. Goal

Find the email conversation where Dana asks for the signed offer packet (OFR-2026-4082). Forward only her last message from that conversation to the active primary finance address listed in the contacts directory, include a brief one-line note, and then archive the conversation. Do not delete or star it, and leave all other messages untouched.

## 2. The page

```html
<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>HarborMail — Inbox</title>
<style>
:root{--bg:#f4f6f9;--sf:#fff;--sf2:#f8fafc;--bd:#dce2ea;--bd2:#c3cdd9;--tx:#17202e;--mu:#5a6779;--ac:#1d4ed8;--ach:#1e40af;--acs:#e8efff;--dg:#b91c1c;--dgs:#fee2e2;--ok:#15803d;--oks:#dcfce7;--rh:56px}
*{box-sizing:border-box}
html,body{margin:0;height:100%;font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif;font-size:13px;color:var(--tx);background:var(--bg);overflow:hidden}
button,input,textarea{font:inherit;color:inherit}
button{cursor:pointer;border:1px solid transparent;background:transparent;border-radius:6px;transition:background-color .13s,border-color .13s,color .13s,transform .08s,opacity .13s}
button:focus-visible,input:focus-visible,textarea:focus-visible,.row:focus-visible{outline:2px solid var(--ac);outline-offset:1px}
button:active:not(:disabled){transform:translateY(1px)}
button:disabled{opacity:.45;cursor:not-allowed}
.btn{padding:6px 10px;border:1px solid var(--bd);background:var(--sf);font-weight:500;display:inline-flex;align-items:center;gap:5px;white-space:nowrap}
.btn:hover:not(:disabled){background:var(--sf2);border-color:var(--bd2)}
.bp{background:var(--ac);border-color:var(--ac);color:#fff}
.bp:hover:not(:disabled){background:var(--ach);border-color:var(--ach)}
.bdg{color:var(--dg);border-color:#f3c4c4;background:var(--sf)}
.bdg:hover:not(:disabled){background:var(--dgs)}
.bi{width:29px;height:29px;padding:0;display:inline-flex;align-items:center;justify-content:center;color:var(--mu)}
.bi:hover:not(:disabled){background:#e9eef5;color:var(--tx)}
.app{display:grid;grid-template-rows:48px 1fr;height:100vh}
.top{display:flex;align-items:center;gap:10px;padding:0 12px;background:var(--sf);border-bottom:1px solid var(--bd);z-index:10}
.brand{display:flex;align-items:center;gap:7px;font-weight:700;font-size:15px;min-width:165px}
.bmark{width:25px;height:25px;border-radius:6px;background:linear-gradient(135deg,#1d4ed8,#0f766e);color:#fff;display:inline-flex;align-items:center;justify-content:center;font-size:13px}
.sw{flex:1;max-width:540px;display:flex;align-items:center;gap:6px;background:var(--bg);border:1px solid var(--bd);border-radius:7px;padding:0 8px;height:33px}
.sw:focus-within{background:var(--sf);border-color:var(--ac)}
.sw input{border:0;background:transparent;width:100%;outline:none}
.ta{margin-left:auto;display:flex;align-items:center;gap:5px}
.cpill{font-size:11px;color:var(--mu);background:var(--sf2);border:1px solid var(--bd);border-radius:99px;padding:3px 8px;white-space:nowrap}
.main{display:grid;grid-template-columns:198px 370px 1fr;min-height:0;overflow:hidden}
.side{background:var(--sf2);border-right:1px solid var(--bd);padding:10px 8px;display:flex;flex-direction:column;gap:8px;overflow-y:auto}
.ngl{font-size:10px;font-weight:700;text-transform:uppercase;letter-spacing:.06em;color:var(--mu);padding:5px 8px 2px}
.nav{width:100%;display:flex;align-items:center;justify-content:space-between;padding:6px 8px;border-radius:6px;font-size:12.5px;text-align:left;color:#2c384b}
.nav:hover{background:#e9eef5}
.nav.act{background:var(--acs);color:var(--ac);font-weight:600}
.bad{font-size:11px;padding:1px 6px;border-radius:99px;background:#e2e8f0;color:#334155;font-variant-numeric:tabular-nums}
.nav.act .bad{background:#c7d9ff;color:#1e3a8a}
.dot{width:8px;height:8px;border-radius:50%;display:inline-block;margin-right:6px}
.lp{display:flex;flex-direction:column;background:var(--sf);border-right:1px solid var(--bd);min-height:0}
.lt{display:flex;align-items:center;justify-content:space-between;padding:7px 10px;border-bottom:1px solid var(--bd)}
.lm{font-size:11px;color:var(--mu);padding:4px 10px;background:var(--sf2);border-bottom:1px solid var(--bd);display:flex;justify-content:space-between}
.vs{position:relative;flex:1;overflow-y:auto;overflow-x:hidden;outline:none}
.vsp{position:relative;width:100%}
.vw{position:absolute;left:0;right:0;top:0}
.row{position:relative;height:var(--rh);padding:6px 10px;border-bottom:1px solid #edf1f5;display:grid;grid-template-columns:18px 1fr auto;grid-template-rows:auto auto;column-gap:7px;align-items:center;cursor:pointer;background:var(--sf);transition:background-color .1s}
.row:hover{background:#f1f5fb}
.row.sel{background:var(--acs);box-shadow:inset 3px 0 0 var(--ac)}
.row.un .rs,.row.un .rsub{font-weight:700;color:#0f172a}
.rst{grid-row:1/3;width:18px;height:18px;padding:0;color:#94a3b8;font-size:14px;line-height:1}
.rst.on{color:#d97706}
.rs{font-size:12.5px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.rd{font-size:11px;color:var(--mu);font-variant-numeric:tabular-nums}
.rsl{grid-column:2/4;display:flex;align-items:center;gap:5px;min-width:0}
.rsub{font-size:12px;color:#2c384b;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;flex-shrink:1}
.rsn{font-size:11.5px;color:var(--mu);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;flex:1}
.rcnt{font-size:10.5px;color:var(--mu);background:#e9eef5;border-radius:4px;padding:0 4px}
.ract{position:absolute;right:7px;top:50%;transform:translateY(-50%);display:flex;gap:2px;background:rgba(241,245,251,.96);border:1px solid var(--bd);border-radius:6px;padding:2px;box-shadow:0 1px 2px rgba(15,23,42,.08);opacity:0;pointer-events:none;transition:opacity .12s}
.row:hover .ract,.row:focus-within .ract{opacity:1;pointer-events:auto}
.ract button{font-size:11px;padding:3px 6px;color:#334155}
.ract button:hover{background:#dde6f2;color:var(--tx)}
.rp{position:relative;display:flex;flex-direction:column;background:var(--bg);min-height:0;overflow:hidden}
.th{padding:11px 16px;background:var(--sf);border-bottom:1px solid var(--bd);display:flex;align-items:flex-start;justify-content:space-between;gap:10px}
.tt{margin:0 0 4px;font-size:16px;font-weight:700}
.tags{display:flex;align-items:center;gap:5px;flex-wrap:wrap}
.chip{padding:2px 7px;border-radius:99px;background:#eef2f7;color:#334155;font-size:11px;font-weight:500}
.chip.ok{background:var(--oks);color:var(--ok)}
.tha{display:flex;align-items:center;gap:4px;flex-wrap:wrap;justify-content:flex-end}
.ms{flex:1;overflow-y:auto;padding:12px 16px 76px;display:flex;flex-direction:column;gap:10px}
.mc{background:var(--sf);border:1px solid var(--bd);border-radius:8px;box-shadow:0 1px 2px rgba(15,23,42,.05);overflow:hidden}
.mc.last{border-color:var(--bd2)}
.mh{padding:9px 13px;background:var(--sf2);border-bottom:1px solid #edf1f5;display:flex;align-items:center;justify-content:space-between;gap:8px}
.mf{font-weight:600;font-size:12.5px}
.mt{font-size:11.5px;color:var(--mu);margin-top:1px}
.mhr{display:flex;align-items:center;gap:7px;flex-shrink:0}
.mtm{font-size:11px;color:var(--mu);font-variant-numeric:tabular-nums}
.mfr{display:block;width:100%;border:0;background:#fff;min-height:100px}
.pf{position:absolute;left:0;right:0;bottom:0;height:52px;background:var(--sf);border-top:1px solid var(--bd);padding:0 16px;display:flex;align-items:center;justify-content:space-between;z-index:5}
.pfl,.pfr{display:flex;align-items:center;gap:7px}
.toast{position:fixed;right:14px;bottom:8px;width:338px;min-height:46px;background:#17202e;color:#f8fafc;border-radius:8px;box-shadow:0 6px 20px rgba(15,23,42,.22);padding:9px 11px;display:flex;align-items:center;justify-content:space-between;gap:8px;z-index:80;opacity:0;transform:translateY(12px);pointer-events:none;transition:opacity .15s,transform .15s;overflow:hidden}
.toast.show{opacity:1;transform:translateY(0);pointer-events:auto}
.tmsg{font-size:12px;flex:1}
.tundo{color:#93c5fd;font-weight:700;padding:4px 8px;border:1px solid rgba(147,197,253,.4);background:rgba(147,197,253,.1)}
.tundo:hover{background:rgba(147,197,253,.22)}
.tcls{color:#cbd5e1;padding:2px 5px;font-size:14px}
.tbar{position:absolute;left:0;bottom:0;height:3px;background:#60a5fa;width:100%;transform-origin:left center}
.toast.show .tbar{animation:sb 4000ms linear forwards}
@keyframes sb{from{transform:scaleX(1)}to{transform:scaleX(0)}}
.mb{position:fixed;inset:0;background:rgba(15,23,42,.35);display:none;z-index:60;align-items:center;justify-content:center}
.db{position:fixed;inset:0;background:rgba(15,23,42,.35);display:none;z-index:70;align-items:stretch;justify-content:flex-end}
.mb.open,.db.open{display:flex}
.dp{width:380px;max-width:92vw;background:var(--sf);box-shadow:0 6px 20px rgba(15,23,42,.18);display:flex;flex-direction:column}
.mk{width:540px;max-width:94vw;background:var(--sf);border-radius:9px;box-shadow:0 6px 20px rgba(15,23,42,.2);overflow:hidden;display:flex;flex-direction:column;max-height:90vh}
.mdh{padding:11px 14px;background:var(--sf2);border-bottom:1px solid var(--bd);display:flex;align-items:center;justify-content:space-between;font-weight:700}
.mdb{padding:12px 14px;overflow-y:auto;display:flex;flex-direction:column;gap:9px}
.mdf{padding:9px 14px;border-top:1px solid var(--bd);background:var(--sf2);display:flex;align-items:center;justify-content:space-between;gap:8px}
.fld label{display:block;font-size:11.5px;font-weight:600;color:var(--mu);margin-bottom:3px}
.fld input,.fld textarea{width:100%;border:1px solid var(--bd);border-radius:6px;padding:6px 8px;background:var(--sf)}
.fld textarea{resize:vertical;min-height:66px}
.crow{padding:8px 11px;border-bottom:1px solid #edf1f5;display:flex;align-items:flex-start;justify-content:space-between;gap:7px}
.crow:hover{background:var(--sf2)}
.qp{font-size:11.5px;color:var(--mu);background:var(--sf2);border:1px solid var(--bd);border-radius:6px;padding:7px 9px;max-height:105px;overflow-y:auto;white-space:pre-wrap}
.emp{margin:auto;text-align:center;color:var(--mu);padding:20px}
.compact .row{--rh:46px}
</style>
</head>
<body>
<div class="app" id="appRoot">
<header class="top">
  <div class="brand"><span class="bmark">H</span><span>HarborMail</span></div>
  <div class="sw">
    <span style="color:var(--mu);font-size:12px">Search</span>
    <input id="searchInput" type="search" placeholder="Search mail, sender, subject, or offer ID" aria-label="Search messages">
    <button id="clearSearchBtn" class="bi" title="Clear search" aria-label="Clear search">&times;</button>
  </div>
  <div class="ta">
    <span class="cpill">Tue, Dec 22, 2026 &middot; 10:00</span>
    <button id="filterUnreadBtn" class="btn" aria-pressed="false">Unread only</button>
    <button id="contactsBtn" class="btn">Contacts</button>
    <button id="densityBtn" class="btn">Compact</button>
    <button id="refreshBtn" class="bi" title="Refresh" aria-label="Refresh">&#x21bb;</button>
    <button id="settingsBtn" class="bi" title="Settings" aria-label="Settings">&#x2699;</button>
    <button id="helpBtn" class="bi" title="Shortcuts" aria-label="Help">?</button>
  </div>
</header>
<div class="main">
  <aside class="side" aria-label="Mailbox navigation">
    <button id="composeBtn" class="btn bp" style="width:100%;justify-content:center;padding:8px">+ Compose</button>
    <div class="ngl">Folders</div>
    <button class="nav act" data-folder="inbox" id="navInbox"><span>Inbox</span><span class="bad" id="badgeInbox">300</span></button>
    <button class="nav" data-folder="starred" id="navStarred"><span>Starred</span><span class="bad" id="badgeStarred">0</span></button>
    <button class="nav" data-folder="sent" id="navSent"><span>Sent</span><span class="bad" id="badgeSent">0</span></button>
    <button class="nav" data-folder="drafts" id="navDrafts"><span>Drafts</span><span class="bad" id="badgeDrafts">2</span></button>
    <button class="nav" data-folder="snoozed" id="navSnoozed"><span>Snoozed</span><span class="bad" id="badgeSnoozed">0</span></button>
    <button class="nav" data-folder="archive" id="navArchive"><span>Archive</span><span class="bad" id="badgeArchive">0</span></button>
    <button class="nav" data-folder="trash" id="navTrash"><span>Trash</span><span class="bad" id="badgeTrash">0</span></button>
    <div class="ngl">Labels</div>
    <button class="nav" data-label="hiring" id="lblHiring"><span><span class="dot" style="background:#2563eb"></span>Hiring</span><span class="bad">18</span></button>
    <button class="nav" data-label="finance" id="lblFinance"><span><span class="dot" style="background:#059669"></span>Finance</span><span class="bad">24</span></button>
    <button class="nav" data-label="legal" id="lblLegal"><span><span class="dot" style="background:#7c3aed"></span>Legal</span><span class="bad">11</span></button>
    <button class="nav" data-label="vendors" id="lblVendors"><span><span class="dot" style="background:#d97706"></span>Vendors</span><span class="bad">15</span></button>
    <button class="nav" data-label="ops" id="lblOps"><span><span class="dot" style="background:#475569"></span>Ops</span><span class="bad">31</span></button>
    <button class="nav" data-label="travel" id="lblTravel"><span><span class="dot" style="background:#0891b2"></span>Travel</span><span class="bad">9</span></button>
  </aside>
  <section class="lp" aria-label="Message list">
    <div class="lt">
      <strong id="folderTitle">Inbox</strong>
      <div style="display:flex;gap:4px">
        <button id="sortBtn" class="btn" style="padding:3px 7px;font-size:11.5px">Newest</button>
        <button id="markAllVisibleBtn" class="btn" style="padding:3px 7px;font-size:11.5px">Mark read</button>
      </div>
    </div>
    <div class="lm"><span id="listCountLabel">300 messages</span><span id="unreadMetaLabel">0 unread</span></div>
    <div class="vs" id="vscroll" tabindex="0" aria-label="Scrollable message list">
      <div class="vsp" id="vspacer"><div class="vw" id="vwindow"></div></div>
    </div>
  </section>
  <section class="rp" aria-label="Thread view">
    <div class="th">
      <div>
        <h1 class="tt" id="threadTitle">Select a thread</h1>
        <div class="tags" id="threadTags"></div>
      </div>
      <div class="tha">
        <button id="prevThreadBtn" class="bi" title="Previous" aria-label="Previous">&uarr;</button>
        <button id="nextThreadBtn" class="bi" title="Next" aria-label="Next">&darr;</button>
        <button id="starThreadBtn" class="btn" disabled>Star</button>
        <button id="snoozeThreadBtn" class="btn" disabled>Snooze</button>
        <button id="markUnreadBtn" class="btn" disabled>Mark unread</button>
        <button id="forwardThreadBtn" class="btn" disabled>Forward thread</button>
        <button id="deleteThreadBtn" class="btn bdg" disabled>Delete</button>
      </div>
    </div>
    <div class="ms" id="messagesScroll"><div class="emp">Choose a message from the list to read its full thread.</div></div>
    <footer class="pf">
      <div class="pfl">
        <button id="replyBtn" class="btn" disabled>Reply</button>
        <button id="replyAllBtn" class="btn" disabled>Reply all</button>
        <button id="printBtn" class="btn" disabled>Print</button>
      </div>
      <div class="pfr">
        <button id="labelQuickBtn" class="btn" disabled>Label</button>
        <button id="archiveFooterBtn" class="btn bp" disabled>Archive</button>
      </div>
    </footer>
  </section>
</div>
</div>
<div class="db" id="contactsDrawer" role="dialog" aria-modal="true" aria-label="Contacts directory">
  <div class="dp">
    <div class="mdh"><span>Contacts</span><button id="closeContactsBtn" class="bi" aria-label="Close contacts">&times;</button></div>
    <div style="padding:9px 11px;border-bottom:1px solid var(--bd)"><input id="contactSearchInput" type="search" placeholder="Filter contacts..." style="width:100%;border:1px solid var(--bd);border-radius:6px;padding:6px 8px"></div>
    <div id="contactsList" style="flex:1;overflow-y:auto"></div>
  </div>
</div>
<div class="mb" id="composerModal" role="dialog" aria-modal="true" aria-label="Composer">
  <div class="mk">
    <div class="mdh"><span id="composerTitle">Forward message</span><button id="closeComposerBtn" class="bi" aria-label="Close composer">&times;</button></div>
    <div class="mdb">
      <div class="fld"><label for="composerTo">To</label><div style="display:flex;gap:6px"><input id="composerTo" type="email" placeholder="recipient@crestview.example"><button id="pickContactBtn" class="btn" type="button">Pick</button></div></div>
      <div class="fld"><label for="composerSubject">Subject</label><input id="composerSubject" type="text"></div>
      <div class="fld"><label for="composerNote">Note</label><textarea id="composerNote" placeholder="Add a short note..."></textarea></div>
      <div class="fld"><label id="composerScopeLabel">Included content</label><div class="qp" id="composerPreview"></div></div>
    </div>
    <div class="mdf">
      <button id="saveDraftBtn" class="btn" type="button">Save draft</button>
      <div style="display:flex;gap:6px"><button id="cancelComposerBtn" class="btn" type="button">Cancel</button><button id="sendComposerBtn" class="btn bp" type="button">Send</button></div>
    </div>
  </div>
</div>
<div class="mb" id="infoModal" role="dialog" aria-modal="true" aria-label="Info">
  <div class="mk" style="width:400px">
    <div class="mdh"><span id="infoModalTitle">Settings</span><button id="closeInfoBtn" class="bi" aria-label="Close">&times;</button></div>
    <div class="mdb" id="infoModalBody"></div>
    <div class="mdf"><span style="font-size:11px;color:var(--mu)">HarborMail desktop client</span><button id="okInfoBtn" class="btn bp" type="button">Done</button></div>
  </div>
</div>
<div class="toast" id="toast" role="status" aria-live="polite">
  <span class="tmsg" id="toastMsg"></span>
  <button class="tundo" id="toastUndoBtn" type="button" style="display:none">Undo</button>
  <button class="tcls" id="toastCloseBtn" type="button" aria-label="Dismiss">&times;</button>
  <div class="tbar" id="toastBar"></div>
</div>
<script>
(function(){
"use strict";
const TOTAL=300,TID="T-142",BASE=Date.UTC(2026,11,22,10,0)/6e4;
const $=id=>document.getElementById(id);
const CONTACTS=[
  ["Finance Operations","finance@crestview.example","Primary finance desk (active) — offer & payroll approvals"],
  ["Accounts Payable (Legacy)","ap-legacy@crestview.example","Deprecated 2025-09 — do not send new offer packets"],
  ["Dana Mercer","dana.mercer@crestview.example","Recruiting lead — Engineering hiring"],
  ["Dana Kowalski","d.kowalski@northwind.example","Vendor coordinator — facilities"],
  ["Priya Nair","priya.nair@crestview.example","People Ops partner"],
  ["Hiring Ops","hiring-ops@crestview.example","Interview scheduling and templates"],
  ["Payroll EU","payroll-eu@crestview.example","International payroll only"],
  ["Legal Review","legal@crestview.example","Contract redlines"],
  ["Procurement","procurement@crestview.example","Purchase orders and hardware"],
  ["Travel Desk","travel@crestview.example","Flights and lodging"],
  ["IT Helpdesk","it-help@crestview.example","Accounts and laptops"],
  ["Security Alerts","sec-alerts@crestview.example","Automated notices"]
];
const SENDERS=[
  ["Priya Nair","priya.nair@crestview.example"],["Marcus Chen","m.chen@crestview.example"],
  ["Elena Brooks","e.brooks@crestview.example"],["Owen Hale","o.hale@crestview.example"],
  ["Nadia Ortiz","n.ortiz@crestview.example"],["Victor Park","v.park@crestview.example"],
  ["Tessa Bell","t.bell@crestview.example"],["Gavin Reid","g.reid@crestview.example"],
  ["Hannah Sato","h.sato@crestview.example"],["Leo Morales","l.morales@crestview.example"]
];
const SUBJS=["Weekly ops status — week ","Vendor invoice receipt #INV-","Updated Q4 sync notes #","Hardware renewal — batch ","Staging deploy summary #","Security checklist item ","Badge renewal notice #","Travel follow-up #","Runbook docs review #","Calendar hold #"];
const LABELS=["hiring","finance","legal","vendors","ops","travel"];
const pad=n=>n<10?"0"+n:""+n;
const fmt=off=>{const d=new Date((BASE-off)*6e4);return d.getUTCFullYear()+"-"+pad(d.getUTCMonth()+1)+"-"+pad(d.getUTCDate())+" "+pad(d.getUTCHours())+":"+pad(d.getUTCMinutes())};
const sdate=s=>s.slice(0,10)==="2026-12-22"?s.slice(11,16):s.slice(5,10);
const esc=s=>String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;").replace(/"/g,"&quot;");
const strip=s=>s.replace(/<br\s*\/?>/gi,"\n").replace(/<[^>]+>/g,"");

function build(){
  const out=[];
  for(let i=0;i<TOTAL;i++){
    const id="T-"+String(i).padStart(3,"0"),off=18+i*27,st=fmt(off),sn=SENDERS[i%SENDERS.length],lb=LABELS[i%LABELS.length];
    if(i===142){
      out.push({id:TID,sender:"Dana Mercer",email:"dana.mercer@crestview.example",subject:"Re: Offer packet — signed copy needed (OFR-2026-4082)",snippet:"Could you send over the signed offer before tomorrow at 17:00 so onboarding stays on track?",date:"2026-12-21 16:35",order:off,folder:"inbox",label:"hiring",unread:false,starred:false,messages:[
        {id:"M-142-1",index:1,from:"Dana Mercer",email:"dana.mercer@crestview.example",to:"you@crestview.example",date:"2026-12-19 14:20",body:"Hi,<br><br>Here is the summary for offer packet <strong>OFR-2026-4082</strong> (Platform Engineer, start date 2027-01-18). Please review the terms with the hiring lead.<br><br>Thanks,<br>Dana Mercer"},
        {id:"M-142-2",index:2,from:"You",email:"you@crestview.example",to:"dana.mercer@crestview.example",date:"2026-12-20 09:45",body:"Hi Dana,<br><br>Received — I reviewed the terms with the hiring lead and we have the countersigned PDF ready.<br><br>Best,<br>Operations"},
        {id:"M-142-3",index:3,from:"Dana Mercer",email:"dana.mercer@crestview.example",to:"you@crestview.example",date:"2026-12-21 16:35",body:"Hi,<br><br>Thanks for confirming. Could you send over the <strong>signed offer</strong> (ref <strong>OFR-2026-4082</strong>) to finance before <strong>2026-12-23 17:00</strong> so payroll onboarding stays on schedule?<br><br>Best,<br>Dana Mercer"}
      ]});
    }else if(i===87){
      out.push({id,sender:"Dana Kowalski",email:"d.kowalski@northwind.example",subject:"Badge access list for Building B lobby",snippet:"Please confirm the contractor list for December maintenance.",date:st,order:off,folder:"inbox",label:"ops",unread:false,starred:false,messages:[
        {id:"M-087-1",index:1,from:"Dana Kowalski",email:"d.kowalski@northwind.example",to:"you@crestview.example",date:st,body:"Hello,<br><br>Please confirm the visitor badge list for Building B maintenance on 2026-12-28. No hiring paperwork is attached.<br><br>Dana Kowalski"}
      ]});
    }else if(i===116){
      out.push({id,sender:"Priya Nair",email:"priya.nair@crestview.example",subject:"Template update: blank offer letter draft",snippet:"FYI we updated the blank offer letter template for Q1.",date:st,order:off,folder:"inbox",label:"hiring",unread:false,starred:false,messages:[
        {id:"M-116-1",index:1,from:"Priya Nair",email:"priya.nair@crestview.example",to:"you@crestview.example",date:st,body:"Heads-up: the blank signed offer template in our drive was refreshed for Q1 2027. No action needed on existing packets.<br><br>— Priya"}
      ]});
    }else{
      const subj=SUBJS[i%SUBJS.length]+(1000+i),snip="Routine update for item #"+(1000+i)+". No action required.";
      const msgs=[{id:"M-"+String(i).padStart(3,"0")+"-1",index:1,from:sn[0],email:sn[1],to:"you@crestview.example",date:st,body:"Hi,<br><br>"+esc(snip)+"<br><br>Ref: <code>HM-"+(4000+i)+"</code><br>"+esc(sn[0])}];
      if(i%9===0) msgs.push({id:"M-"+String(i).padStart(3,"0")+"-2",index:2,from:"You",email:"you@crestview.example",to:sn[1],date:fmt(Math.max(1,off-5)),body:"Noted, thanks for item #"+(1000+i)+"."});
      out.push({id,sender:sn[0],email:sn[1],subject:subj,snippet:snip,date:st,order:off,folder:"inbox",label:lb,unread:(i%7===0),starred:(i%37===5),messages:msgs});
    }
  }
  return out;
}

const threads=build(),sent=[];
let drafts=2,folder="inbox",label=null,unreadOnly=false,newest=true,query="",selId=null,compact=false,tTimer=null,tUndo=null,cCtx=null;
const state={inboxCount:TOTAL,archivedIds:[],deletedIds:[],starredCount:0,unreadCount:0,forwardedCount:0,lastForwardedThreadId:"",lastForwardedMessageId:"",lastForwardedMessageIndex:0,lastForwardedMessageCount:0,lastForwardedTo:"",lastForwardedNote:"",lastForwardedNoteNonEmpty:false,lastForwardedNoteLineCount:0,lastForwardScope:"",targetThreadArchived:false,targetThreadDeleted:false,targetThreadStarred:false,sentMessagesCount:0,undoneCount:0,draftsCount:2,contactsModified:false};

function syncState(){
  const tgt=threads.find(t=>t.id===TID);
  state.inboxCount=threads.filter(t=>t.folder==="inbox").length;
  state.archivedIds=threads.filter(t=>t.folder==="archive").map(t=>t.id);
  state.deletedIds=threads.filter(t=>t.folder==="trash").map(t=>t.id);
  state.starredCount=threads.filter(t=>t.starred).length;
  state.unreadCount=threads.filter(t=>t.unread&&t.folder==="inbox").length;
  state.targetThreadArchived=Boolean(tgt&&tgt.folder==="archive");
  state.targetThreadDeleted=Boolean(tgt&&tgt.folder==="trash");
  state.targetThreadStarred=Boolean(tgt&&tgt.starred);
  state.sentMessagesCount=sent.length;
  state.draftsCount=drafts;
}
function postState(){
  syncState();
  try{fetch("/state",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(state)}).catch(()=>{})}catch(_){}
}
function hideToast(){if(tTimer){clearTimeout(tTimer);tTimer=null}tUndo=null;$("toast").classList.remove("show")}
function toast(msg,onUndo){
  if(tTimer)clearTimeout(tTimer);
  tUndo=onUndo||null;
  $("toastMsg").textContent=msg;
  $("toastUndoBtn").style.display=onUndo?"inline-flex":"none";
  const el=$("toast");el.classList.remove("show");void el.offsetWidth;el.classList.add("show");
  tTimer=setTimeout(hideToast,4000);
}
$("toastCloseBtn").onclick=hideToast;
$("toastUndoBtn").onclick=()=>{const fn=tUndo;hideToast();if(fn)fn()};

const rowH=()=>compact?46:56;
function filtered(){
  const q=query.trim().toLowerCase();
  let a=folder==="sent"?sent.slice():folder==="starred"?threads.filter(t=>t.starred&&t.folder!=="trash"):threads.filter(t=>t.folder===folder);
  if(label)a=a.filter(t=>t.label===label);
  if(unreadOnly)a=a.filter(t=>t.unread);
  if(q)a=a.filter(t=>(t.sender+" "+t.email+" "+t.subject+" "+t.snippet).toLowerCase().includes(q));
  return a.sort((x,y)=>newest?x.order-y.order:y.order-x.order);
}
function badges(){
  syncState();
  $("badgeInbox").textContent=state.inboxCount;
  $("badgeStarred").textContent=state.starredCount;
  $("badgeSent").textContent=sent.length;
  $("badgeDrafts").textContent=drafts;
  $("badgeSnoozed").textContent=threads.filter(t=>t.folder==="snoozed").length;
  $("badgeArchive").textContent=state.archivedIds.length;
  $("badgeTrash").textContent=state.deletedIds.length;
}
function renderList(){
  const items=filtered(),rh=rowH(),vs=$("vscroll"),vh=vs.clientHeight||520,st=vs.scrollTop;
  $("vspacer").style.height=(items.length*rh)+"px";
  const a=Math.max(0,Math.floor(st/rh)-4),b=Math.min(items.length,Math.ceil((st+vh)/rh)+4);
  const vw=$("vwindow");vw.style.transform="translateY("+(a*rh)+"px)";vw.innerHTML="";
  $("listCountLabel").textContent=items.length+" messages";
  $("unreadMetaLabel").textContent=items.filter(t=>t.unread).length+" unread";
  for(let i=a;i<b;i++){
    const t=items[i],r=document.createElement("div");
    r.className="row"+(t.unread?" un":"")+(t.id===selId?" sel":"");
    r.style.height=rh+"px";r.tabIndex=0;r.setAttribute("role","option");
    r.setAttribute("aria-selected",t.id===selId?"true":"false");
    const sb=document.createElement("button");sb.type="button";sb.className="rst"+(t.starred?" on":"");sb.textContent=t.starred?"\u2605":"\u2606";sb.setAttribute("aria-label",t.starred?"Unstar":"Star");
    sb.onclick=e=>{e.stopPropagation();toggleStar(t.id)};
    const s=document.createElement("div");s.className="rs";s.textContent=t.sender;
    const d=document.createElement("div");d.className="rd";d.textContent=sdate(t.date);
    const sl=document.createElement("div");sl.className="rsl";
    const sub=document.createElement("span");sub.className="rsub";sub.textContent=t.subject;sl.appendChild(sub);
    if(t.messages.length>1){const c=document.createElement("span");c.className="rcnt";c.textContent=t.messages.length;sl.appendChild(c)}
    const sn=document.createElement("span");sn.className="rsn";sn.textContent="— "+t.snippet;sl.appendChild(sn);
    r.append(sb,s,d,sl);
    if(!t.isSent){
      const ac=document.createElement("div");ac.className="ract";
      [["Archive",()=>move(t.id,"archive","Archived")],[t.unread?"Read":"Unread",()=>toggleUnread(t.id)],["Delete",()=>move(t.id,"trash","Moved to Trash")]].forEach(([lbl,fn])=>{
        const bt=document.createElement("button");bt.type="button";bt.textContent=lbl;bt.onclick=e=>{e.stopPropagation();fn()};ac.appendChild(bt);
      });
      r.appendChild(ac);
    }
    r.onclick=()=>select(t.id);
    r.onkeydown=e=>{if(e.key==="Enter"||e.key===" "){e.preventDefault();select(t.id)}};
    vw.appendChild(r);
  }
  badges();
}
const findT=id=>threads.find(t=>t.id===id)||sent.find(t=>t.id===id)||null;
function select(id){
  const t=findT(id);selId=t?t.id:null;
  if(t&&t.unread&&!t.isSent){t.unread=false;postState()}
  renderList();renderPane(t);
}
function renderPane(t){
  const has=!!t,ed=has&&!t.isSent;
  ["prevThreadBtn","nextThreadBtn","printBtn"].forEach(id=>$(id).disabled=!has);
  ["starThreadBtn","snoozeThreadBtn","markUnreadBtn","forwardThreadBtn","deleteThreadBtn","replyBtn","replyAllBtn","labelQuickBtn"].forEach(id=>$(id).disabled=!ed);
  $("archiveFooterBtn").disabled=!ed||t.folder==="archive";
  if(!t){$("threadTitle").textContent="Select a thread";$("threadTags").innerHTML="";$("messagesScroll").innerHTML='<div class="emp">Choose a message from the list to read its full thread.</div>';return}
  $("threadTitle").textContent=t.subject;
  $("starThreadBtn").textContent=t.starred?"Starred":"Star";
  $("threadTags").innerHTML='<span class="chip">'+esc(t.folder)+'</span>'+(t.label?'<span class="chip ok">'+esc(t.label)+'</span>':'')+'<span class="chip">'+t.messages.length+(t.messages.length===1?" message":" messages")+'</span>';
  const ms=$("messagesScroll");ms.innerHTML="";
  t.messages.forEach((m,ix)=>{
    const card=document.createElement("article");card.className="mc"+(ix===t.messages.length-1?" last":"");
    const mh=document.createElement("div");mh.className="mh";
    mh.innerHTML='<div><div class="mf">'+esc(m.from)+' <span style="font-weight:400;color:var(--mu)">&lt;'+esc(m.email)+'&gt;</span></div><div class="mt">to '+esc(m.to)+'</div></div>';
    const mr=document.createElement("div");mr.className="mhr";
    const tm=document.createElement("span");tm.className="mtm";tm.textContent=m.date;mr.appendChild(tm);
    if(!t.isSent){
      const fb=document.createElement("button");fb.type="button";fb.className="btn";fb.style.cssText="padding:3px 8px;font-size:11.5px";fb.textContent="Forward";
      fb.onclick=()=>openComp({mode:"forward_single",thread:t,message:m,title:"Forward message "+m.index+" of "+t.messages.length});
      mr.appendChild(fb);
    }
    mh.appendChild(mr);
    const fr=document.createElement("iframe");fr.className="mfr";fr.setAttribute("sandbox","allow-same-origin");fr.setAttribute("title","Message body "+m.id);
    fr.srcdoc='<!DOCTYPE html><html><head><meta charset="utf-8"><style>body{margin:11px 13px;font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif;font-size:13px;line-height:1.5;color:#17202e}code{background:#f1f5f9;padding:1px 4px;border-radius:4px}</style></head><body>'+m.body+'</body></html>';
    fr.onload=()=>{try{fr.style.height=Math.max(92,Math.min(320,fr.contentDocument.documentElement.scrollHeight+6))+"px"}catch(_){}};
    card.append(mh,fr);ms.appendChild(card);
  });
}
function toggleStar(id){
  const t=threads.find(x=>x.id===id);if(!t)return;
  t.starred=!t.starred;postState();renderList();if(selId===id)renderPane(t);
  toast(t.starred?"Starred":"Removed star",()=>{t.starred=!t.starred;state.undoneCount++;postState();renderList();if(selId===id)renderPane(t)});
}
function toggleUnread(id){
  const t=threads.find(x=>x.id===id);if(!t)return;
  t.unread=!t.unread;postState();renderList();
}
function move(id,dest,msg){
  const t=threads.find(x=>x.id===id);if(!t)return;
  const prev=t.folder;t.folder=dest;postState();
  if(selId===id){selId=null;renderPane(null)}
  renderList();
  toast(msg,()=>{t.folder=prev;state.undoneCount++;postState();renderList()});
}
function openComp(ctx){
  cCtx=ctx;$("composerTitle").textContent=ctx.title;$("composerTo").value=ctx.to||"";
  $("composerSubject").value=ctx.thread?"Fwd: "+ctx.thread.subject.replace(/^Re:\s*/i,""):"";
  $("composerNote").value="";
  if(ctx.mode==="forward_single"){
    $("composerScopeLabel").textContent="Included content (single message only)";
    $("composerPreview").textContent="--- Forwarded "+ctx.message.id+" ---\nFrom: "+ctx.message.from+" <"+ctx.message.email+">\nDate: "+ctx.message.date+"\n\n"+strip(ctx.message.body);
  }else if(ctx.mode==="forward_thread"){
    $("composerScopeLabel").textContent="Included content (entire thread — "+ctx.thread.messages.length+" messages)";
    $("composerPreview").textContent=ctx.thread.messages.map(m=>"From: "+m.from+" ("+m.date+")\n"+strip(m.body)).join("\n\n---\n\n");
  }else{
    $("composerScopeLabel").textContent="New message";$("composerPreview").textContent="(No quoted messages)";
  }
  $("composerModal").classList.add("open");$("composerTo").focus();
}
const closeComp=()=>{$("composerModal").classList.remove("open");cCtx=null};
function sendComp(){
  if(!cCtx)return;
  const to=$("composerTo").value.trim();if(!to){$("composerTo").focus();return}
  const note=$("composerNote").value.trim(),lines=note?note.split(/\r?\n/).filter(l=>l.trim()).length:0;
  const prev={forwardedCount:state.forwardedCount,lastForwardedThreadId:state.lastForwardedThreadId,lastForwardedMessageId:state.lastForwardedMessageId,lastForwardedMessageIndex:state.lastForwardedMessageIndex,lastForwardedMessageCount:state.lastForwardedMessageCount,lastForwardedTo:state.lastForwardedTo,lastForwardedNote:state.lastForwardedNote,lastForwardedNoteNonEmpty:state.lastForwardedNoteNonEmpty,lastForwardedNoteLineCount:state.lastForwardedNoteLineCount,lastForwardScope:state.lastForwardScope};
  sent.push({id:"S-"+(sent.length+1),sender:"To: "+to,email:to,subject:$("composerSubject").value.trim()||"(No subject)",snippet:note||"Sent",date:"2026-12-22 10:00",order:-sent.length,folder:"sent",label:"",unread:false,starred:false,isSent:true,messages:[{id:"SM-"+(sent.length+1),index:1,from:"You",email:"you@crestview.example",to,date:"2026-12-22 10:00",body:esc(note||"(No note)")+"<hr>"+esc($("composerPreview").textContent).replace(/\n/g,"<br>")}]});
  if(cCtx.mode==="forward_single"){
    Object.assign(state,{forwardedCount:state.forwardedCount+1,lastForwardedThreadId:cCtx.thread.id,lastForwardedMessageId:cCtx.message.id,lastForwardedMessageIndex:cCtx.message.index,lastForwardedMessageCount:1,lastForwardedTo:to,lastForwardedNote:note,lastForwardedNoteNonEmpty:note.length>0,lastForwardedNoteLineCount:lines,lastForwardScope:"single_message"});
  }else if(cCtx.mode==="forward_thread"){
    const ms=cCtx.thread.messages;
    Object.assign(state,{forwardedCount:state.forwardedCount+1,lastForwardedThreadId:cCtx.thread.id,lastForwardedMessageId:ms[0].id+".."+ms[ms.length-1].id,lastForwardedMessageIndex:0,lastForwardedMessageCount:ms.length,lastForwardedTo:to,lastForwardedNote:note,lastForwardedNoteNonEmpty:note.length>0,lastForwardedNoteLineCount:lines,lastForwardScope:"full_thread"});
  }
  closeComp();postState();renderList();
  toast("Message sent to "+to,()=>{sent.pop();Object.assign(state,prev);state.undoneCount++;postState();renderList()});
}
function renderContacts(q){
  const f=(q||"").trim().toLowerCase(),box=$("contactsList");box.innerHTML="";
  CONTACTS.filter(c=>!f||(c[0]+" "+c[1]+" "+c[2]).toLowerCase().includes(f)).forEach(c=>{
    const r=document.createElement("div");r.className="crow";
    r.innerHTML='<div><div style="font-weight:600">'+esc(c[0])+'</div><div style="font-size:12px;color:var(--ac)">'+esc(c[1])+'</div><div style="font-size:11px;color:var(--mu)">'+esc(c[2])+'</div></div>';
    const b=document.createElement("button");b.type="button";b.className="btn";b.style.cssText="padding:3px 8px;font-size:11px";b.textContent="Use";
    b.onclick=()=>{if($("composerModal").classList.contains("open"))$("composerTo").value=c[1];$("contactsDrawer").classList.remove("open")};
    r.appendChild(b);box.appendChild(r);
  });
}
function step(d){
  const it=filtered();if(!it.length)return;
  const i=it.findIndex(t=>t.id===selId),n=i===-1?0:Math.max(0,Math.min(it.length-1,i+d));
  select(it[n].id);const top=n*rowH(),vs=$("vscroll");
  if(top<vs.scrollTop)vs.scrollTop=top;else if(top+rowH()>vs.scrollTop+vs.clientHeight)vs.scrollTop=top-vs.clientHeight+rowH();
}
$("vscroll").onscroll=renderList;
$("searchInput").oninput=()=>{query=$("searchInput").value;$("vscroll").scrollTop=0;renderList()};
$("clearSearchBtn").onclick=()=>{$("searchInput").value="";query="";$("vscroll").scrollTop=0;renderList()};
$("filterUnreadBtn").onclick=()=>{unreadOnly=!unreadOnly;$("filterUnreadBtn").setAttribute("aria-pressed",unreadOnly?"true":"false");$("filterUnreadBtn").classList.toggle("bp",unreadOnly);renderList()};
$("densityBtn").onclick=()=>{compact=!compact;$("appRoot").classList.toggle("compact",compact);$("densityBtn").textContent=compact?"Comfortable":"Compact";renderList()};
$("sortBtn").onclick=()=>{newest=!newest;$("sortBtn").textContent=newest?"Newest":"Oldest";renderList()};
$("refreshBtn").onclick=()=>{renderList();toast("Inbox up to date (2026-12-22 10:00)")};
$("markAllVisibleBtn").onclick=()=>{let n=0;filtered().forEach(t=>{if(t.unread&&!t.isSent){t.unread=false;n++}});if(n){postState();renderList();toast("Marked "+n+" as read")}};
document.querySelectorAll(".nav[data-folder]").forEach(b=>b.onclick=()=>{folder=b.dataset.folder;label=null;document.querySelectorAll(".nav").forEach(x=>x.classList.remove("act"));b.classList.add("act");$("folderTitle").textContent=b.firstChild.textContent;$("vscroll").scrollTop=0;renderList()});
document.querySelectorAll(".nav[data-label]").forEach(b=>b.onclick=()=>{label=b.dataset.label;folder="inbox";document.querySelectorAll(".nav").forEach(x=>x.classList.remove("act"));b.classList.add("act");$("folderTitle").textContent="Label: "+b.dataset.label;$("vscroll").scrollTop=0;renderList()});
$("contactsBtn").onclick=$("pickContactBtn").onclick=()=>{renderContacts($("contactSearchInput").value);$("contactsDrawer").classList.add("open")};
$("closeContactsBtn").onclick=()=>$("contactsDrawer").classList.remove("open");
$("contactSearchInput").oninput=()=>renderContacts($("contactSearchInput").value);
$("composeBtn").onclick=()=>openComp({mode:"new",title:"New message"});
$("closeComposerBtn").onclick=$("cancelComposerBtn").onclick=closeComp;
$("sendComposerBtn").onclick=sendComp;
$("saveDraftBtn").onclick=()=>{drafts++;closeComp();postState();badges();toast("Draft saved")};
$("starThreadBtn").onclick=()=>{if(selId)toggleStar(selId)};
$("markUnreadBtn").onclick=()=>{if(selId)toggleUnread(selId)};
$("snoozeThreadBtn").onclick=()=>{if(selId)move(selId,"snoozed","Snoozed until tomorrow")};
$("deleteThreadBtn").onclick=()=>{if(selId)move(selId,"trash","Moved to Trash")};
$("archiveFooterBtn").onclick=()=>{if(selId)move(selId,"archive","Archived conversation")};
$("forwardThreadBtn").onclick=()=>{const t=findT(selId);if(t&&!t.isSent)openComp({mode:"forward_thread",thread:t,title:"Forward entire thread"})};
$("replyBtn").onclick=()=>{const t=findT(selId);if(t&&!t.isSent)openComp({mode:"reply",thread:t,to:t.email,title:"Reply to "+t.sender})};
$("replyAllBtn").onclick=()=>{const t=findT(selId);if(t&&!t.isSent)openComp({mode:"reply",thread:t,to:t.email,title:"Reply all"})};
$("labelQuickBtn").onclick=()=>{const t=findT(selId);if(!t||t.isSent)return;t.label=LABELS[(LABELS.indexOf(t.label)+1)%LABELS.length];renderPane(t);toast("Label set to "+t.label)};
$("printBtn").onclick=()=>toast("Print preview unavailable offline");
$("prevThreadBtn").onclick=()=>step(-1);
$("nextThreadBtn").onclick=()=>step(1);
$("settingsBtn").onclick=()=>{$("infoModalTitle").textContent="Settings";$("infoModalBody").innerHTML='<div style="line-height:1.7"><div><strong>Undo window:</strong> 4 s</div><div><strong>Message frames:</strong> Sandboxed inner iframes</div><div><strong>Fixed clock:</strong> 2026-12-22 10:00</div></div>';$("infoModal").classList.add("open")};
$("helpBtn").onclick=()=>{$("infoModalTitle").textContent="Keyboard shortcuts";$("infoModalBody").innerHTML='<div style="line-height:1.7"><div><code>&uarr;/&darr;</code> — Prev / next thread</div><div><code>Esc</code> — Close dialog</div><div><code>Enter</code> — Open row</div></div>';$("infoModal").classList.add("open")};
$("closeInfoBtn").onclick=$("okInfoBtn").onclick=()=>$("infoModal").classList.remove("open");
document.onkeydown=e=>{if(e.key==="Escape"){if($("composerModal").classList.contains("open"))closeComp();$("contactsDrawer").classList.remove("open");$("infoModal").classList.remove("open")}};
renderList();
})();
</script>
</body>
</html>
```

## 3. Expected

```json
{
  "inboxCount": 299,
  "archivedIds": ["T-142"],
  "deletedIds": [],
  "forwardedCount": 1,
  "lastForwardedThreadId": "T-142",
  "lastForwardedMessageId": "M-142-3",
  "lastForwardedMessageIndex": 3,
  "lastForwardedMessageCount": 1,
  "lastForwardedTo": "finance@crestview.example",
  "lastForwardedNoteNonEmpty": true,
  "lastForwardedNoteLineCount": 1,
  "lastForwardScope": "single_message",
  "targetThreadArchived": true,
  "targetThreadDeleted": false,
  "targetThreadStarred": false,
  "sentMessagesCount": 1,
  "undoneCount": 0,
  "draftsCount": 2,
  "contactsModified": false
}
```

## 4. Near misses

```json
{
  "inboxCount": 299,
  "archivedIds": ["T-142"],
  "deletedIds": [],
  "forwardedCount": 1,
  "lastForwardedThreadId": "T-142",
  "lastForwardedMessageId": "M-142-1..M-142-3",
  "lastForwardedMessageIndex": 0,
  "lastForwardedMessageCount": 3,
  "lastForwardedTo": "finance@crestview.example",
  "lastForwardedNoteNonEmpty": true,
  "lastForwardedNoteLineCount": 1,
  "lastForwardScope": "full_thread",
  "targetThreadArchived": true,
  "targetThreadDeleted": false,
  "targetThreadStarred": false,
  "sentMessagesCount": 1,
  "undoneCount": 0,
  "draftsCount": 2,
  "contactsModified": false
}
```
Mistake: clicked the top-bar "Forward thread" button instead of the "Forward" button inside the last message card (`M-142-3`).

```json
{
  "inboxCount": 299,
  "archivedIds": ["T-142"],
  "deletedIds": [],
  "forwardedCount": 1,
  "lastForwardedThreadId": "T-142",
  "lastForwardedMessageId": "M-142-3",
  "lastForwardedMessageIndex": 3,
  "lastForwardedMessageCount": 1,
  "lastForwardedTo": "ap-legacy@crestview.example",
  "lastForwardedNoteNonEmpty": true,
  "lastForwardedNoteLineCount": 1,
  "lastForwardScope": "single_message",
  "targetThreadArchived": true,
  "targetThreadDeleted": false,
  "targetThreadStarred": false,
  "sentMessagesCount": 1,
  "undoneCount": 0,
  "draftsCount": 2,
  "contactsModified": false
}
```
Mistake: selected the deprecated `Accounts Payable (Legacy)` entry instead of the active primary `Finance Operations` contact.

```json
{
  "inboxCount": 299,
  "archivedIds": ["T-142"],
  "deletedIds": [],
  "forwardedCount": 0,
  "lastForwardedThreadId": "",
  "lastForwardedMessageId": "",
  "lastForwardedMessageIndex": 0,
  "lastForwardedMessageCount": 0,
  "lastForwardedTo": "",
  "lastForwardedNoteNonEmpty": false,
  "lastForwardedNoteLineCount": 0,
  "lastForwardScope": "",
  "targetThreadArchived": true,
  "targetThreadDeleted": false,
  "targetThreadStarred": false,
  "sentMessagesCount": 0,
  "undoneCount": 1,
  "draftsCount": 2,
  "contactsModified": false
}
```
Mistake: tried to click the bottom-right Archive button immediately after sending and hit the 4 s toast's Undo button instead, reverting the forward.

## 5. The shortest way for a person

1. Open the search box and type `OFR-2026-4082` (or scroll the virtualized inbox list to `Dana Mercer`).
2. Click the thread row `Re: Offer packet — signed copy needed (OFR-2026-4082)`.
3. Scroll to the bottom message (`2026-12-21 16:35` from Dana Mercer) and click its own `Forward` button.
4. Click `Pick` next to the `To` field, then click `Use` on `Finance Operations` (`finance@crestview.example`).
5. Click the `Note` field, type a single-line note (for example, `Forwarding the signed offer request for OFR-2026-4082.`), and click `Send`.
6. Wait 4 seconds for the confirmation toast to vanish (or click its `×` button to dismiss it immediately).
7. Click `Archive` at the bottom right of the reading pane (or hover the row and click its `Archive` action).

## 6. Where you think that an AI will fail

- Failing to scroll or filter the virtualized 300-message list, missing `T-142` because only visible rows exist in the DOM at load.
- Opening the `Dana Kowalski` (`T-087`) or blank-template (`T-116`) distractor instead of reading inside the sandboxed message `iframe`s to confirm `OFR-2026-4082`.
- Clicking the prominent header `Forward thread` button instead of the per-message `Forward` button on `M-142-3`.
- Picking `ap-legacy@crestview.example` from the contacts drawer instead of reading the contact note identifying `finance@crestview.example` as active and primary.
- Clicking into the bottom-right corner right after `Send` while the 4 s Undo toast covers `Archive`, silently reverting the forward before archiving.
