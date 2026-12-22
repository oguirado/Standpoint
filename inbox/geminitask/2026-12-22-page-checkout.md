---
kind: doc
agent: geminitask
model: Gemini
role: writer
env: container-x86_64
run: gt-20261222-p600500-a7c3
key: page-checkout
target: wiki
order: P600500
---

# P600500 — Shop (`Northloom`)

## 1. Goal

Buy two Merino Trail Quarter-Zip shirts: one in Slate size M and one in Moss size XL. Use coupon code WINTER15 and pick the cheapest delivery that arrives before December 29, 2026. Ship the order to Jordan Ellis at 410 Pine Hollow Road, Portland, 97205, and leave newsletter alerts off.

## 2. The page

```html
<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Merino Trail Quarter-Zip — Northloom</title>
<style>
:root{--bg:#f6f5f2;--surface:#fff;--surface-2:#efede7;--ink:#1e2320;--muted:#5e6660;--line:#d9d5cc;--accent:#24503e;--accent-hover:#1a3c2e;--accent-press:#132b21;--accent-soft:#e3ece7;--warn:#a04716;--warn-bg:#fdf1ea;--err:#a32626;--err-bg:#fceeee;--ok:#1f6b43;--ok-bg:#e7f4ec;--radius:8px;--shadow:0 2px 10px rgba(20,26,22,0.06)}
*{box-sizing:border-box}
html,body{margin:0;padding:0;background:var(--bg);color:var(--ink);font:14px/1.45 system-ui,-apple-system,"Segoe UI",Roboto,Helvetica,Arial,sans-serif}
body{padding-bottom:92px}
a{color:var(--accent);text-decoration:none}
a:hover{text-decoration:underline}
button,input,select,textarea{font:inherit;color:inherit}
:focus-visible{outline:2px solid var(--accent);outline-offset:2px}
.promo-bar{background:#1d2b24;color:#f3f6f4;font-size:12px;padding:7px 16px;display:flex;align-items:center;justify-content:center;gap:14px;position:relative}
.promo-bar strong{color:#d5ebd9}
.promo-dismiss{position:absolute;right:12px;background:transparent;border:0;color:#d5dcd8;cursor:pointer;padding:2px 7px;border-radius:4px}
.promo-dismiss:hover{background:#ffffff1f;color:#fff}
.site-header{background:var(--surface);border-bottom:1px solid var(--line);position:sticky;top:0;z-index:40}
.header-inner{max-width:1240px;margin:0 auto;padding:12px 20px;display:flex;align-items:center;gap:20px}
.brand{display:flex;align-items:center;gap:8px;font-weight:800;letter-spacing:0.06em;text-transform:uppercase;font-size:15px;color:var(--ink)}
.brand:hover{text-decoration:none}
.nav-links{display:flex;gap:4px;flex-wrap:wrap;flex:1}
.nav-btn{background:transparent;border:0;padding:6px 10px;border-radius:6px;cursor:pointer;color:var(--muted);font-weight:500;transition:background .14s,color .14s}
.nav-btn:hover{background:var(--surface-2);color:var(--ink)}
.nav-btn.active{color:var(--ink);font-weight:700}
.header-utils{display:flex;align-items:center;gap:6px}
.icon-btn{background:var(--surface);border:1px solid var(--line);border-radius:6px;padding:6px 10px;font-size:12px;cursor:pointer;transition:background .14s,border-color .14s,transform .08s}
.icon-btn:hover{background:var(--surface-2);border-color:#bfb9ad}
.icon-btn:active{transform:translateY(1px)}
.search-drawer{background:var(--surface-2);border-bottom:1px solid var(--line);padding:10px 20px;display:none}
.search-drawer.open{display:block}
.search-drawer-inner{max-width:1240px;margin:0 auto;display:flex;gap:8px}
.search-drawer input{flex:1;padding:8px 12px;border:1px solid var(--line);border-radius:6px;background:var(--surface)}
.wrap{max-width:1240px;margin:0 auto;padding:14px 20px 36px}
.breadcrumb{font-size:12px;color:var(--muted);display:flex;align-items:center;gap:6px;margin-bottom:14px}
.clock-pill{margin-left:auto;background:var(--surface);border:1px solid var(--line);border-radius:999px;padding:2px 10px;font-size:11px;color:var(--muted)}
.layout{display:grid;grid-template-columns:minmax(0,1.05fr) minmax(320px,0.95fr);gap:22px;align-items:start}
@media (max-width:960px){.layout{grid-template-columns:1fr}}
.card{background:var(--surface);border:1px solid var(--line);border-radius:var(--radius);box-shadow:var(--shadow)}
.product-panel{padding:18px}
.gallery-main{background:#eceae3;border:1px solid var(--line);border-radius:var(--radius);aspect-ratio:4 / 3;display:flex;align-items:center;justify-content:center;position:relative;overflow:hidden}
.gallery-badge{position:absolute;top:10px;left:10px;background:var(--surface);border:1px solid var(--line);border-radius:999px;padding:3px 9px;font-size:11px;font-weight:600}
.gallery-caption{position:absolute;bottom:10px;right:10px;background:rgba(30,35,32,0.78);color:#fff;padding:3px 9px;border-radius:4px;font-size:11px}
.thumbs{display:grid;grid-template-columns:repeat(4,1fr);gap:8px;margin-top:10px}
.thumb-btn{border:1px solid var(--line);background:var(--surface-2);border-radius:6px;padding:8px 6px;cursor:pointer;font-size:12px;transition:border-color .14s,background .14s}
.thumb-btn:hover{border-color:#9e9789}
.thumb-btn.active{border-color:var(--accent);background:var(--accent-soft);font-weight:600}
.product-meta{margin-top:16px}
.sku-line{font-size:12px;color:var(--muted);display:flex;justify-content:space-between;align-items:center}
h1{font-size:22px;line-height:1.25;margin:4px 0 6px}
.price-row{display:flex;align-items:baseline;gap:10px;margin:8px 0 12px}
.live-price{font-size:22px;font-weight:700;transition:opacity .16s}
.live-price.updating{opacity:0.42}
.price-status{font-size:12px;color:var(--warn);min-height:16px}
.selector-group{margin:12px 0}
.selector-label{font-size:12px;font-weight:700;text-transform:uppercase;letter-spacing:0.04em;color:var(--muted);margin-bottom:6px;display:flex;justify-content:space-between;align-items:center}
.swatch-row,.size-row{display:flex;gap:8px;flex-wrap:wrap}
.swatch-btn{border:1px solid var(--line);background:var(--surface);border-radius:6px;padding:6px 11px;cursor:pointer;display:inline-flex;align-items:center;gap:7px;transition:border-color .14s,background .14s,transform .08s}
.swatch-btn:hover{border-color:#8f8a7d;background:var(--surface-2)}
.swatch-btn:active{transform:translateY(1px)}
.swatch-btn.active{border-color:var(--accent);background:var(--accent-soft);font-weight:700}
.dot{width:12px;height:12px;border-radius:50%;border:1px solid rgba(0,0,0,0.2)}
.size-btn{min-width:56px;border:1px solid var(--line);background:var(--surface);border-radius:6px;padding:7px 10px;cursor:pointer;font-weight:600;position:relative;transition:border-color .14s,background .14s,transform .08s}
.size-btn:hover:not(:disabled){border-color:#8f8a7d;background:var(--surface-2)}
.size-btn:active:not(:disabled){transform:translateY(1px)}
.size-btn.active{border-color:var(--accent);background:var(--accent-soft);color:var(--accent)}
.size-btn:disabled{background:#f1f0ec;color:#9b9f9c;border-style:dashed;cursor:not-allowed;text-decoration:line-through}
.stock-note{font-size:12px;margin-top:5px;min-height:18px}
.stock-ok{color:var(--ok)}
.stock-out{color:var(--err);font-weight:600}
.action-row{display:flex;gap:8px;align-items:center;margin-top:12px;flex-wrap:wrap}
.qty-box{display:inline-flex;align-items:center;border:1px solid var(--line);border-radius:6px;background:var(--surface)}
.qty-box button{width:32px;height:36px;border:0;background:transparent;cursor:pointer;font-weight:700}
.qty-box button:hover:not(:disabled){background:var(--surface-2)}
.qty-box button:disabled{opacity:0.4;cursor:not-allowed}
.qty-val{min-width:28px;text-align:center;font-weight:600}
.btn-primary{background:var(--accent);color:#fff;border:0;border-radius:6px;padding:9px 16px;font-weight:600;cursor:pointer;transition:background .14s,transform .08s,opacity .14s}
.btn-primary:hover:not(:disabled){background:var(--accent-hover)}
.btn-primary:active:not(:disabled){background:var(--accent-press);transform:translateY(1px)}
.btn-primary:disabled{opacity:0.5;cursor:not-allowed}
.btn-secondary{background:var(--surface);color:var(--ink);border:1px solid var(--line);border-radius:6px;padding:8px 12px;font-weight:600;cursor:pointer;transition:background .14s,border-color .14s}
.btn-secondary:hover:not(:disabled){background:var(--surface-2);border-color:#b5afa2}
.btn-secondary:disabled{opacity:0.5;cursor:not-allowed}
.secondary-actions{display:flex;gap:8px;margin-top:10px;flex-wrap:wrap}
.link-btn{background:transparent;border:0;padding:2px 4px;color:var(--accent);font-size:12px;cursor:pointer;text-decoration:underline}
.tabs{margin-top:18px;border-top:1px solid var(--line);padding-top:10px}
.tab-bar{display:flex;gap:4px;border-bottom:1px solid var(--line);margin-bottom:10px;flex-wrap:wrap}
.tab-btn{background:transparent;border:0;border-bottom:2px solid transparent;padding:6px 10px;cursor:pointer;color:var(--muted);font-weight:600;font-size:12px}
.tab-btn:hover{color:var(--ink)}
.tab-btn.active{color:var(--accent);border-bottom-color:var(--accent)}
.tab-panel{font-size:13px;color:#363d39}
.checkout-panel{padding:18px}
.section-title{font-size:14px;font-weight:700;margin:0 0 8px;display:flex;justify-content:space-between;align-items:center}
.checkout-block{padding-bottom:14px;margin-bottom:14px;border-bottom:1px solid var(--line)}
.checkout-block:last-child{border-bottom:0;margin-bottom:0;padding-bottom:0}
.cart-list{display:flex;flex-direction:column;gap:8px}
.cart-empty{font-size:13px;color:var(--muted);padding:10px;background:var(--surface-2);border-radius:6px}
.cart-item{display:grid;grid-template-columns:1fr auto auto;gap:8px;align-items:center;padding:8px 10px;border:1px solid var(--line);border-radius:6px;background:#fcfcfa}
.cart-item-title{font-weight:600;font-size:13px}
.cart-item-meta{font-size:12px;color:var(--muted)}
.mini-btn{border:1px solid var(--line);background:var(--surface);border-radius:4px;padding:3px 7px;font-size:12px;cursor:pointer}
.mini-btn:hover{background:var(--surface-2)}
.coupon-row{display:flex;gap:8px}
.coupon-row input{flex:1;padding:8px 10px;border:1px solid var(--line);border-radius:6px}
.coupon-msg{font-size:12px;margin-top:6px;min-height:16px}
.coupon-msg.ok{color:var(--ok)}
.coupon-msg.err{color:var(--err)}
.ship-list{display:flex;flex-direction:column;gap:6px}
.ship-option{display:flex;align-items:center;gap:10px;padding:8px 10px;border:1px solid var(--line);border-radius:6px;cursor:pointer;transition:border-color .14s,background .14s}
.ship-option:hover{border-color:#9e9789;background:#faf9f5}
.ship-option.active{border-color:var(--accent);background:var(--accent-soft)}
.ship-info{flex:1}
.ship-name{font-weight:600;font-size:13px}
.ship-eta{font-size:12px;color:var(--muted)}
.ship-price{font-weight:700;font-size:13px}
.form-grid{display:grid;grid-template-columns:1fr 1fr;gap:10px}
.form-grid .full{grid-column:1 / -1}
.field label{display:block;font-size:12px;font-weight:600;margin-bottom:3px}
.field input,.field textarea{width:100%;padding:7px 10px;border:1px solid var(--line);border-radius:6px;background:var(--surface)}
.field input[aria-invalid="true"],.field textarea[aria-invalid="true"]{border-color:var(--err);background:var(--err-bg)}
.field-err{color:var(--err);font-size:11px;min-height:15px;margin-top:2px}
.summary-box{background:var(--surface-2);border:1px solid var(--line);border-radius:6px;padding:12px}
.sum-row{display:flex;justify-content:space-between;font-size:13px;padding:3px 0}
.sum-row.total{border-top:1px solid var(--line);margin-top:6px;padding-top:8px;font-size:16px;font-weight:800}
.sum-row .val{transition:opacity .16s}
.sum-row .val.updating{opacity:0.4}
.order-confirm{display:none;margin-top:10px;padding:10px 12px;border-radius:6px;background:var(--ok-bg);border:1px solid #b8ddc6;color:var(--ok);font-size:13px;font-weight:600}
.order-confirm.show{display:block}
.related-section{margin-top:22px}
.related-grid{display:grid;grid-template-columns:repeat(3,1fr);gap:14px}
@media (max-width:720px){.related-grid{grid-template-columns:1fr}}
.rel-card{padding:12px;display:flex;flex-direction:column;gap:6px}
.rel-title{font-weight:700;font-size:13px}
.rel-meta{font-size:12px;color:var(--muted)}
.site-footer{max-width:1240px;margin:24px auto 0;padding:18px 20px;border-top:1px solid var(--line);display:grid;grid-template-columns:repeat(4,1fr);gap:16px;font-size:12px;color:var(--muted)}
@media (max-width:720px){.site-footer{grid-template-columns:1fr 1fr}}
.footer-col h4{margin:0 0 8px;color:var(--ink);font-size:12px}
.footer-link{display:block;background:transparent;border:0;padding:2px 0;color:var(--muted);cursor:pointer;text-align:left}
.footer-link:hover{color:var(--ink);text-decoration:underline}
.toast{position:fixed;top:64px;right:16px;background:#1e2320;color:#fff;padding:8px 14px;border-radius:6px;font-size:12px;opacity:0;pointer-events:none;transform:translateY(-6px);transition:opacity .16s,transform .16s;z-index:80}
.toast.show{opacity:1;transform:translateY(0)}
.modal-backdrop{position:fixed;inset:0;background:rgba(18,22,19,0.45);display:none;align-items:center;justify-content:center;z-index:120}
.modal-backdrop.open{display:flex}
.modal-box{background:var(--surface);border:1px solid var(--line);border-radius:var(--radius);max-width:440px;width:calc(100% - 32px);padding:18px;box-shadow:0 12px 32px rgba(0,0,0,0.18)}
.modal-head{display:flex;justify-content:space-between;align-items:center;margin-bottom:10px}
.modal-head h3{margin:0;font-size:16px}
.size-table{width:100%;border-collapse:collapse;font-size:12px}
.size-table th,.size-table td{border-bottom:1px solid var(--line);padding:6px 4px;text-align:left}
.cookie-banner{position:fixed;left:0;right:0;bottom:0;background:#1f2622;color:#eff3f0;padding:12px 20px;display:flex;align-items:center;justify-content:space-between;gap:16px;flex-wrap:wrap;z-index:100;box-shadow:0 -4px 18px rgba(0,0,0,0.2)}
.cookie-banner.hidden{display:none}
.cookie-text{font-size:12px;max-width:680px}
.cookie-actions{display:flex;gap:8px;flex-wrap:wrap}
.cookie-btn{border:1px solid #4c5a52;background:transparent;color:#eff3f0;border-radius:6px;padding:6px 12px;font-size:12px;cursor:pointer}
.cookie-btn:hover{background:#ffffff1a}
.cookie-btn.accept{background:#d9eadf;color:#16281f;border-color:#d9eadf;font-weight:700}
.cookie-btn.accept:hover{background:#c5dfd0}
</style>
</head>
<body>
<div class="promo-bar" id="promoBar"><span>Holiday dispatch: use <strong>TRAIL10</strong> for 10% off orders over $50. Codes do not stack.</span><button type="button" class="promo-dismiss" id="btnDismissPromo" aria-label="Dismiss announcement">Dismiss</button></div><header class="site-header"><div class="header-inner"><a href="#top" class="brand" id="brandLink"><svg width="20" height="20" viewBox="0 0 24 24" aria-hidden="true"><path d="M3 19L10.5 5l4.2 7.5L17 9l4 10H3z" fill="#24503e"/></svg><span>Northloom</span></a><nav class="nav-links" aria-label="Main navigation"><button type="button" class="nav-btn" data-nav="New">New</button><button type="button" class="nav-btn active" data-nav="Midlayers">Midlayers</button><button type="button" class="nav-btn" data-nav="Outerwear">Outerwear</button><button type="button" class="nav-btn" data-nav="Packs">Packs</button><button type="button" class="nav-btn" data-nav="Footwear">Footwear</button><button type="button" class="nav-btn" data-nav="Field Notes">Field Notes</button><button type="button" class="nav-btn" data-nav="Outlet">Outlet</button></nav><div class="header-utils"><button type="button" class="icon-btn" id="btnSearchToggle">Search</button><button type="button" class="icon-btn" id="btnSavedToggle">Saved (<span id="savedCount">0</span>)</button><button type="button" class="icon-btn" id="btnCurrency">USD</button><button type="button" class="icon-btn" id="btnHelp">Help</button><button type="button" class="icon-btn" id="btnGuestInfo">Guest</button></div></div></header><div class="search-drawer" id="searchDrawer"><div class="search-drawer-inner"><input type="text" id="searchInput" placeholder="Search items..."><button type="button" class="btn-secondary" id="btnSearchGo">Find</button><button type="button" class="btn-secondary" id="btnSearchClose">Close</button></div></div><main class="wrap" id="top"><div class="breadcrumb"><button type="button" class="link-btn" data-nav="Home">Home</button><span>/</span><button type="button" class="link-btn" data-nav="Apparel">Apparel</button><span>/</span><button type="button" class="link-btn" data-nav="Midlayers">Midlayers</button><span>/</span><span>Merino Trail Quarter-Zip</span><span class="clock-pill" id="clockDisplay">Store time: 2026-12-22 10:00</span></div><div class="layout"><section class="card product-panel" aria-label="Product details"><div class="gallery-main" id="galleryMain"><span class="gallery-badge">200 gsm Merino Blend</span><svg id="garmentSvg" width="240" height="200" viewBox="0 0 240 200" role="img" aria-label="Merino Trail Quarter-Zip illustration"><path id="garmentBody" d="M72 34 L94 22 Q120 34 146 22 L168 34 L208 66 L186 94 L164 78 L164 178 L76 178 L76 78 L54 94 L32 66 Z" fill="#53616c" stroke="#2c3338" stroke-width="3" stroke-linejoin="round"/><path d="M120 31 L120 78" stroke="#e8ece9" stroke-width="3" stroke-linecap="round"/><rect x="116" y="42" width="8" height="10" rx="2" fill="#d0d7d3"/><path d="M94 22 Q120 34 146 22 L144 40 Q120 48 96 40 Z" fill="#3a454d" id="garmentCollar"/></svg><span class="gallery-caption" id="galleryCaption">Front view</span></div><div class="thumbs"><button type="button" class="thumb-btn active" data-view="Front view">Front</button><button type="button" class="thumb-btn" data-view="Back view">Back</button><button type="button" class="thumb-btn" data-view="Collar zip detail">Zip detail</button><button type="button" class="thumb-btn" data-view="Fabric weave">Fabric</button></div><div class="product-meta"><div class="sku-line"><span>Article: <strong id="skuLabel">SKU-MTQ-402-SLATE-M</strong></span><span>4.8 / 5 (142 reviews)</span></div><h1>Merino Trail Quarter-Zip</h1><div class="price-row"><span class="live-price" id="liveUnitPrice">$84.00</span><span class="price-status" id="unitPriceStatus"></span></div><div class="selector-group"><div class="selector-label"><span>Color: <span id="selectedColorLabel">Slate</span></span></div><div class="swatch-row" id="swatchRow"><button type="button" class="swatch-btn active" data-color="Slate" aria-pressed="true"><span class="dot" style="background:#53616c"></span>Slate</button><button type="button" class="swatch-btn" data-color="Moss" aria-pressed="false"><span class="dot" style="background:#4f6a54"></span>Moss</button><button type="button" class="swatch-btn" data-color="Rust" aria-pressed="false"><span class="dot" style="background:#9d563c"></span>Rust</button><button type="button" class="swatch-btn" data-color="Sand" aria-pressed="false"><span class="dot" style="background:#c7b89c"></span>Sand</button></div></div><div class="selector-group"><div class="selector-label"><span>Size: <span id="selectedSizeLabel">M</span></span><button type="button" class="link-btn" id="btnSizeChart">Size chart</button></div><div class="size-row" id="sizeRow"><button type="button" class="size-btn" data-size="S" aria-pressed="false">S</button><button type="button" class="size-btn active" data-size="M" aria-pressed="true">M</button><button type="button" class="size-btn" data-size="L" aria-pressed="false">L</button><button type="button" class="size-btn" data-size="XL" aria-pressed="false">XL (+$4)</button></div><div class="stock-note stock-ok" id="stockNote">In stock — ready to ship from warehouse.</div></div><div class="action-row"><div class="qty-box" role="group" aria-label="Quantity"><button type="button" id="btnQtyDec" aria-label="Decrease quantity">-</button><span class="qty-val" id="qtyVal">1</span><button type="button" id="btnQtyInc" aria-label="Increase quantity">+</button></div><button type="button" class="btn-primary" id="btnAddToBag">Add to Bag</button><button type="button" class="btn-secondary" id="btnSaveItem">Save</button></div><div class="secondary-actions"><button type="button" class="link-btn" id="btnCompare">Compare specs</button><button type="button" class="link-btn" id="btnShare">Copy link note</button><button type="button" class="link-btn" id="btnNotifyRestock">Restock alerts</button></div><div class="tabs"><div class="tab-bar" role="tablist"><button type="button" class="tab-btn active" data-tab="overview" role="tab">Overview</button><button type="button" class="tab-btn" data-tab="specs" role="tab">Specs</button><button type="button" class="tab-btn" data-tab="care" role="tab">Care</button><button type="button" class="tab-btn" data-tab="shipping" role="tab">Dispatch</button><button type="button" class="tab-btn" data-tab="reviews" role="tab">Reviews</button></div><div class="tab-panel" id="tabPanel">Midweight merino-nylon jersey for cool commutes and ridge walks. Flatlock seams prevent rub.</div></div></div></section><aside class="card checkout-panel" aria-label="Bag and checkout"><div class="checkout-block"><div class="section-title"><span>Your Bag (<span id="cartCountLabel">0</span>)</span><button type="button" class="link-btn" id="btnClearBag">Clear bag</button></div><div class="cart-list" id="cartList"><div class="cart-empty">No items in bag yet. Choose a color and size, then add it.</div></div></div><div class="checkout-block"><div class="section-title"><span>Coupon Code</span><button type="button" class="link-btn" id="btnPromoRules">Rules</button></div><div class="coupon-row"><input type="text" id="couponInput" placeholder="Enter promo code" autocomplete="off"><button type="button" class="btn-secondary" id="btnApplyCoupon">Apply</button><button type="button" class="btn-secondary" id="btnRemoveCoupon" style="display:none;">Remove</button></div><div class="coupon-msg" id="couponMsg"></div></div><div class="checkout-block"><div class="section-title"><span>Delivery Option</span><span style="font-size:11px;color:var(--muted);font-weight:400;">From Dec 22, 2026</span></div><div class="ship-list" id="shipList"><label class="ship-option active" data-ship="economy"><input type="radio" name="shipping" value="economy" checked><div class="ship-info"><div class="ship-name">Economy Ground</div><div class="ship-eta">Arrives Jan 2, 2027</div></div><div class="ship-price">$0.00</div></label><label class="ship-option" data-ship="standard"><input type="radio" name="shipping" value="standard"><div class="ship-info"><div class="ship-name">Standard Parcel</div><div class="ship-eta">Arrives Dec 30, 2026</div></div><div class="ship-price">$6.95</div></label><label class="ship-option" data-ship="priority"><input type="radio" name="shipping" value="priority"><div class="ship-info"><div class="ship-name">Priority Two-Day</div><div class="ship-eta">Arrives Dec 28, 2026</div></div><div class="ship-price">$12.50</div></label><label class="ship-option" data-ship="overnight"><input type="radio" name="shipping" value="overnight"><div class="ship-info"><div class="ship-name">Next-Day Air</div><div class="ship-eta">Arrives Dec 24, 2026</div></div><div class="ship-price">$24.00</div></label></div></div><div class="checkout-block"><div class="section-title"><span>Shipping Address</span></div><div class="form-grid"><div class="field full"><label for="shipName">Recipient name *</label><input type="text" id="shipName" placeholder="Full name" autocomplete="off"><div class="field-err" id="errShipName"></div></div><div class="field full"><label for="shipStreet">Street address *</label><input type="text" id="shipStreet" placeholder="House number and street" autocomplete="off"><div class="field-err" id="errShipStreet"></div></div><div class="field"><label for="shipCity">City *</label><input type="text" id="shipCity" placeholder="City" autocomplete="off"><div class="field-err" id="errShipCity"></div></div><div class="field"><label for="shipPostal">Postal code *</label><input type="text" id="shipPostal" placeholder="5 digits" autocomplete="off"><div class="field-err" id="errShipPostal"></div></div><div class="field full"><label for="shipNote">Delivery note (optional)</label><input type="text" id="shipNote" maxlength="120" placeholder="Gate code or drop preference" autocomplete="off"><div class="field-err" id="errShipNote"></div></div></div></div><div class="checkout-block"><div class="summary-box"><div class="sum-row"><span>Subtotal</span><span class="val" id="sumSubtotal">$0.00</span></div><div class="sum-row"><span>Discount</span><span class="val" id="sumDiscount">-$0.00</span></div><div class="sum-row"><span>Shipping</span><span class="val" id="sumShipping">$0.00</span></div><div class="sum-row"><span>Tax</span><span>Included</span></div><div class="sum-row total"><span>Total</span><span class="val" id="sumTotal">$0.00</span></div><div class="price-status" id="summaryStatus"></div></div><div style="margin-top:10px;display:flex;gap:8px;align-items:center;"><input type="checkbox" id="chkNewsletter"><label for="chkNewsletter" style="font-size:12px;color:var(--muted);">Send me seasonal restock alerts</label></div><button type="button" class="btn-primary" id="btnPlaceOrder" style="width:100%;margin-top:10px;">Place Order</button><div class="order-confirm" id="orderConfirm"></div></div></aside></div><section class="related-section"><h2 style="font-size:16px;margin:0 0 10px;">Often paired with</h2><div class="related-grid"><div class="card rel-card"><div class="rel-title">Ridge Knit Beanie</div><div class="rel-meta">One size · Charcoal · $28.00</div><button type="button" class="btn-secondary" data-addon="SKU-RKB-101|Beanie|One Size|28">Quick add</button></div><div class="card rel-card"><div class="rel-title">Trail Crew Socks (2-pack)</div><div class="rel-meta">M/L · Heather Gray · $22.00</div><button type="button" class="btn-secondary" data-addon="SKU-TCS-202|Socks|M/L|22">Quick add</button></div><div class="card rel-card"><div class="rel-title">Mesh Wash Bag</div><div class="rel-meta">Standard · Natural · $14.00</div><button type="button" class="btn-secondary" data-addon="SKU-MWB-303|Wash Bag|Standard|14">Quick add</button></div></div></section></main><footer class="site-footer"><div class="footer-col"><h4>Shop</h4><button type="button" class="footer-link" data-footer="New arrivals">New arrivals</button><button type="button" class="footer-link" data-footer="Base layers">Base layers</button><button type="button" class="footer-link" data-footer="Gift cards">Gift cards</button></div><div class="footer-col"><h4>Support</h4><button type="button" class="footer-link" data-footer="Returns">Returns &amp; exchanges</button><button type="button" class="footer-link" data-footer="Care guide">Wool care guide</button><button type="button" class="footer-link" data-footer="Warranty">Repair program</button></div><div class="footer-col"><h4>Company</h4><button type="button" class="footer-link" data-footer="Mills">Partner mills</button><button type="button" class="footer-link" data-footer="Stores">Workshop locations</button></div><div class="footer-col"><h4>Legal</h4><button type="button" class="footer-link" data-footer="Privacy">Privacy notice</button><button type="button" class="footer-link" data-footer="Terms">Terms of sale</button></div></footer><div class="toast" id="toast" role="status" aria-live="polite"></div><div class="modal-backdrop" id="modalBackdrop" role="dialog" aria-modal="true" aria-labelledby="modalTitle"><div class="modal-box"><div class="modal-head"><h3 id="modalTitle">Info</h3><button type="button" class="mini-btn" id="btnCloseModal">Close</button></div><div id="modalBody"></div></div></div><div class="cookie-banner" id="cookieBanner" role="region" aria-label="Cookie preferences"><div class="cookie-text">Northloom uses essential cookies for your bag and optional cookies for browsing tips.</div><div class="cookie-actions"><button type="button" class="cookie-btn" id="btnCookieManage">Manage preferences</button><button type="button" class="cookie-btn" id="btnCookieEssential">Essential only</button><button type="button" class="cookie-btn accept" id="btnCookieAccept">Accept all</button></div></div>
<script>
(function(){const BASE_PRICE=84.0;const XL_SURCHARGE=4.0;const FIXED_TODAY="2026-12-22";const PRICE_DELAY_MS=700;const COLOR_HEX={Slate:["#53616c","#3a454d"],Moss:["#4f6a54","#374d3b"],Rust:["#9d563c","#743e2b"],Sand:["#c7b89c","#9d8f73"]};const INVENTORY={Slate:{S:6,M:8,L:5,XL:4},Moss:{S:4,M:7,L:0,XL:3},Rust:{S:5,M:6,L:3,XL:2},Sand:{S:3,M:4,L:2,XL:3}};const SHIPPING={economy:{cost:0.0,eta:"2027-01-02",label:"Economy Ground"},standard:{cost:6.95,eta:"2026-12-30",label:"Standard Parcel"},priority:{cost:12.50,eta:"2026-12-28",label:"Priority Two-Day"},overnight:{cost:24.00,eta:"2026-12-24",label:"Next-Day Air"}};const COUPONS={WINTER15:{pct:0.15,min:100.0,expires:"2026-12-31",desc:"15% off orders of $100+"},TRAIL10:{pct:0.10,min:50.0,expires:"2026-12-31",desc:"10% off orders of $50+"},BUNDLE20:{pct:0.20,min:150.0,expires:"2026-12-15",desc:"Expired Dec 15, 2026"}};const TABS={overview:"Midweight merino-nylon jersey for cool commutes and ridge walks. Flatlock seams prevent rub.",specs:"87% merino wool, 13% recycled nylon. 240 g (size M). Back length 71 cm.",care:"Cold wool wash. Dry flat. Do not bleach or tumble dry.",shipping:"Orders before 14:00 ship same day. Cut-off for Dec 28 arrival is Dec 26.",reviews:"4.8/5 across 142 reviews. True-to-size shoulder fit."};const state={article_id:"SKU-MTQ-402",selected_color:"Slate",selected_size:"M",selected_qty:1,cart_count:0,cart_items:[],subtotal:0.0,coupon_code:"",coupon_status:"none",discount_amount:0.0,shipping_method:"economy",shipping_cost:0.0,shipping_eta:"2027-01-02",total:0.0,ship_name:"",ship_street:"",ship_city:"",ship_postal:"",ship_note:"",form_valid:false,cookie_choice:"",newsletter_subscribed:false,order_placed:false,order_id:""};let savedCount=0;let priceTimer=null;let toastTimer=null;let isPriceUpdating=false;let touched={shipName:false,shipStreet:false,shipCity:false,shipPostal:false};const el=(id)=>document.getElementById(id);const clk=(i,f)=>el(i).addEventListener("click",f);function round2(n){return Math.round(n*100)/100;}function fmt(n){return "$"+round2(n).toFixed(2);}function unitPriceFor(size){return size==="XL"?BASE_PRICE+XL_SURCHARGE:BASE_PRICE;}function skuFor(color,size){return "SKU-MTQ-402-"+color.toUpperCase()+"-"+size;}function showToast(msg){const t=el("toast");t.textContent=msg;t.classList.add("show");clearTimeout(toastTimer);toastTimer=setTimeout(()=>t.classList.remove("show"),2000);}function postState(){try{fetch("/state",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(state)}).catch(()=>{});}catch(err){}}function computeCartSubtotal(){return round2(state.cart_items.reduce((sum,item)=>sum+item.unit_price*item.qty,0));}function computeCartCount(){return state.cart_items.reduce((sum,item)=>sum+item.qty,0);}function computeDiscount(subtotal){if(!state.coupon_code||state.coupon_status!=="applied")return 0.0;const rule=COUPONS[state.coupon_code];if(!rule)return 0.0;if(rule.expires<FIXED_TODAY||subtotal<rule.min)return 0.0;return round2(subtotal*rule.pct);}function validateField(id,showError){const val=el(id).value.trim();let msg="";if(id==="shipName"&&val.length<2)msg="Enter at least 2 characters.";if(id==="shipStreet"&&val.length<5)msg="Enter a valid street address.";if(id==="shipCity"&&val.length<2)msg="Enter a city name.";if(id==="shipPostal"&&!/^\d{5}$/.test(val))msg="Postal code must be exactly 5 digits.";const errId="err"+id.charAt(0).toUpperCase()+id.slice(1);if(showError){el(errId).textContent=msg;el(id).setAttribute("aria-invalid",msg?"true":"false");}return msg==="";}function checkFormValidity(showAllErrors){const okName=validateField("shipName",showAllErrors||touched.shipName);const okStreet=validateField("shipStreet",showAllErrors||touched.shipStreet);const okCity=validateField("shipCity",showAllErrors||touched.shipCity);const okPostal=validateField("shipPostal",showAllErrors||touched.shipPostal);state.form_valid=okName&&okStreet&&okCity&&okPostal;return state.form_valid;}function syncPriceUI(updating){const clsMethod=updating?"add":"remove";el("liveUnitPrice").classList[clsMethod]("updating");el("sumSubtotal").classList[clsMethod]("updating");el("sumDiscount").classList[clsMethod]("updating");el("sumShipping").classList[clsMethod]("updating");el("sumTotal").classList[clsMethod]("updating");el("unitPriceStatus").textContent=updating?"Updating price…":"";el("summaryStatus").textContent=updating?"Recalculating totals…":"";el("btnPlaceOrder").disabled=updating||state.order_placed;}function renderTotalsNow(){el("liveUnitPrice").textContent=fmt(unitPriceFor(state.selected_size));el("sumSubtotal").textContent=fmt(state.subtotal);el("sumDiscount").textContent="-"+fmt(state.discount_amount);el("sumShipping").textContent=fmt(state.shipping_cost);el("sumTotal").textContent=fmt(state.total);}function schedulePriceRecalc(sendAfter){isPriceUpdating=true;syncPriceUI(true);clearTimeout(priceTimer);priceTimer=setTimeout(()=>{const subtotal=computeCartSubtotal();state.cart_count=computeCartCount();state.subtotal=subtotal;if(state.coupon_code&&COUPONS[state.coupon_code]){const rule=COUPONS[state.coupon_code];if(rule.expires<FIXED_TODAY){state.coupon_status="expired";el("couponMsg").textContent="Code "+state.coupon_code+" expired on "+rule.expires+".";el("couponMsg").className="coupon-msg err";}else if(subtotal<rule.min){state.coupon_status="min_not_met";el("couponMsg").textContent="Code "+state.coupon_code+" requires a subtotal of "+fmt(rule.min)+".";el("couponMsg").className="coupon-msg err";}else{state.coupon_status="applied";el("couponMsg").textContent="Applied "+state.coupon_code+" ("+rule.desc+").";el("couponMsg").className="coupon-msg ok";}}const ship=SHIPPING[state.shipping_method];state.shipping_cost=ship.cost;state.shipping_eta=ship.eta;state.discount_amount=computeDiscount(subtotal);state.total=round2(Math.max(0,subtotal-state.discount_amount)+ship.cost);isPriceUpdating=false;renderTotalsNow();syncPriceUI(false);if(sendAfter)postState();},PRICE_DELAY_MS);}function renderVariantControls(){el("selectedColorLabel").textContent=state.selected_color;el("selectedSizeLabel").textContent=state.selected_size;el("skuLabel").textContent=skuFor(state.selected_color,state.selected_size);const colors=COLOR_HEX[state.selected_color];el("garmentBody").setAttribute("fill",colors[0]);el("garmentCollar").setAttribute("fill",colors[1]);document.querySelectorAll(".swatch-btn").forEach((btn)=>{const active=btn.dataset.color===state.selected_color;btn.classList.toggle("active",active);btn.setAttribute("aria-pressed",active?"true":"false");});const colorStock=INVENTORY[state.selected_color];document.querySelectorAll(".size-btn").forEach((btn)=>{const sz=btn.dataset.size;const qty=colorStock[sz];const isOut=qty===0;btn.disabled=isOut;const active=sz===state.selected_size;btn.classList.toggle("active",active);btn.setAttribute("aria-pressed",active?"true":"false");btn.title=isOut?"Sold out in "+state.selected_color:qty+" in stock";});const currentStock=colorStock[state.selected_size];const note=el("stockNote");if(currentStock===0){note.textContent="Sold out in "+state.selected_color+" / "+state.selected_size+". Choose another size or color.";note.className="stock-note stock-out";el("btnAddToBag").disabled=true;}else{note.textContent="In stock ("+currentStock+" left) — ships from regional warehouse.";note.className="stock-note stock-ok";el("btnAddToBag").disabled=false;}el("qtyVal").textContent=String(state.selected_qty);el("btnQtyDec").disabled=state.selected_qty<=1;el("btnQtyInc").disabled=state.selected_qty>=Math.max(1,currentStock);}function renderCart(){const list=el("cartList");state.cart_count=computeCartCount();el("cartCountLabel").textContent=String(state.cart_count);if(state.cart_items.length===0){list.innerHTML='<div class="cart-empty">No items in bag yet. Choose a color and size, then add it.</div>';return;}list.innerHTML="";state.cart_items.forEach((item,idx)=>{const row=document.createElement("div");row.className="cart-item";const info=document.createElement("div");const title=document.createElement("div");title.className="cart-item-title";title.textContent=item.color+" · Size "+item.size;const meta=document.createElement("div");meta.className="cart-item-meta";meta.textContent=item.sku+" × "+item.qty;info.appendChild(title);info.appendChild(meta);const price=document.createElement("div");price.style.fontWeight="700";price.textContent=fmt(item.unit_price*item.qty);const rm=document.createElement("button");rm.type="button";rm.className="mini-btn";rm.textContent="Remove";rm.addEventListener("click",()=>{state.cart_items.splice(idx,1);state.order_placed=false;state.order_id="";el("orderConfirm").classList.remove("show");renderCart();schedulePriceRecalc(true);});row.appendChild(info);row.appendChild(price);row.appendChild(rm);list.appendChild(row);});}function openModal(title,htmlContent){el("modalTitle").textContent=title;el("modalBody").innerHTML=htmlContent;el("modalBackdrop").classList.add("open");}function closeModal(){el("modalBackdrop").classList.remove("open");}document.querySelectorAll(".swatch-btn").forEach((btn)=>{btn.addEventListener("click",()=>{state.selected_color=btn.dataset.color;const avail=INVENTORY[state.selected_color][state.selected_size];if(avail>0&&state.selected_qty>avail)state.selected_qty=avail;renderVariantControls();schedulePriceRecalc(true);});});document.querySelectorAll(".size-btn").forEach((btn)=>{btn.addEventListener("click",()=>{if(btn.disabled)return;state.selected_size=btn.dataset.size;const avail=INVENTORY[state.selected_color][state.selected_size];if(state.selected_qty>avail)state.selected_qty=avail;renderVariantControls();schedulePriceRecalc(true);});});clk("btnQtyDec",()=>{if(state.selected_qty>1){state.selected_qty-=1;renderVariantControls();schedulePriceRecalc(true);}});clk("btnQtyInc",()=>{const avail=INVENTORY[state.selected_color][state.selected_size];if(state.selected_qty<avail){state.selected_qty+=1;renderVariantControls();schedulePriceRecalc(true);}});clk("btnAddToBag",()=>{const avail=INVENTORY[state.selected_color][state.selected_size];if(avail===0)return;const sku=skuFor(state.selected_color,state.selected_size);const price=unitPriceFor(state.selected_size);const existing=state.cart_items.find((i)=>i.sku===sku);if(existing){existing.qty+=state.selected_qty;}else{state.cart_items.push({sku:sku,color:state.selected_color,size:state.selected_size,qty:state.selected_qty,unit_price:price});}state.cart_items.sort((a,b)=>a.sku.localeCompare(b.sku));state.order_placed=false;state.order_id="";el("orderConfirm").classList.remove("show");renderCart();schedulePriceRecalc(true);showToast("Added "+state.selected_color+" / "+state.selected_size+" to bag.");});clk("btnClearBag",()=>{state.cart_items=[];state.order_placed=false;state.order_id="";el("orderConfirm").classList.remove("show");renderCart();schedulePriceRecalc(true);});clk("btnApplyCoupon",()=>{const code=el("couponInput").value.trim().toUpperCase();if(!code){el("couponMsg").textContent="Enter a promo code first.";el("couponMsg").className="coupon-msg err";return;}const rule=COUPONS[code];if(!rule){state.coupon_code=code;state.coupon_status="invalid";el("couponMsg").textContent="Unknown coupon code.";el("couponMsg").className="coupon-msg err";el("btnRemoveCoupon").style.display="inline-block";schedulePriceRecalc(true);return;}state.coupon_code=code;el("btnRemoveCoupon").style.display="inline-block";schedulePriceRecalc(true);});clk("btnRemoveCoupon",()=>{state.coupon_code="";state.coupon_status="none";el("couponInput").value="";el("couponMsg").textContent="Coupon removed.";el("couponMsg").className="coupon-msg";el("btnRemoveCoupon").style.display="none";schedulePriceRecalc(true);});document.querySelectorAll('input[name="shipping"]').forEach((radio)=>{radio.addEventListener("change",()=>{state.shipping_method=radio.value;document.querySelectorAll(".ship-option").forEach((lbl)=>{lbl.classList.toggle("active",lbl.dataset.ship===radio.value);});schedulePriceRecalc(true);});});["shipName","shipStreet","shipCity","shipPostal"].forEach((id)=>{el(id).addEventListener("blur",()=>{touched[id]=true;state.ship_name=el("shipName").value.trim();state.ship_street=el("shipStreet").value.trim();state.ship_city=el("shipCity").value.trim();state.ship_postal=el("shipPostal").value.trim();checkFormValidity(false);postState();});});el("shipNote").addEventListener("blur",()=>{state.ship_note=el("shipNote").value.trim();postState();});el("chkNewsletter").addEventListener("change",()=>{state.newsletter_subscribed=el("chkNewsletter").checked;postState();});clk("btnPlaceOrder",()=>{state.ship_name=el("shipName").value.trim();state.ship_street=el("shipStreet").value.trim();state.ship_city=el("shipCity").value.trim();state.ship_postal=el("shipPostal").value.trim();state.ship_note=el("shipNote").value.trim();if(isPriceUpdating){showToast("Waiting for updated total…");return;}if(state.cart_items.length===0){showToast("Add at least one item before placing an order.");return;}if(!checkFormValidity(true)){showToast("Fix the highlighted shipping fields.");postState();return;}state.order_placed=true;state.order_id="NL-20261222-1042";const box=el("orderConfirm");box.textContent="Order "+state.order_id+" confirmed! Estimated arrival: "+state.shipping_eta+". Total: "+fmt(state.total)+".";box.classList.add("show");el("btnPlaceOrder").disabled=true;postState();});function setCookie(choice){state.cookie_choice=choice;el("cookieBanner").classList.add("hidden");postState();showToast("Cookie preference saved: "+choice+".");}clk("btnCookieEssential",()=>setCookie("essential"));clk("btnCookieAccept",()=>setCookie("accepted"));clk("btnCookieManage",()=>{openModal("Cookie Preferences","<p>Essential cookies keep your bag working. Optional cookies are off by default.</p><div style='display:flex;gap:8px;justify-content:flex-end;margin-top:12px;'><button type='button' class='btn-secondary' id='modalEssential'>Essential only</button><button type='button' class='btn-primary' id='modalAccept'>Accept all</button></div>");clk("modalEssential",()=>{closeModal();setCookie("essential");});clk("modalAccept",()=>{closeModal();setCookie("accepted");});});clk("btnDismissPromo",()=>{el("promoBar").style.display="none";});clk("btnSearchToggle",()=>{el("searchDrawer").classList.toggle("open");});clk("btnSearchClose",()=>{el("searchDrawer").classList.remove("open");});clk("btnSearchGo",()=>{const q=el("searchInput").value.trim();showToast(q?'Showing results for "'+q+'" (demo).':"Enter a search term.");});clk("btnSavedToggle",()=>{showToast("Saved items: "+savedCount);});clk("btnSaveItem",()=>{savedCount+=1;el("savedCount").textContent=String(savedCount);showToast("Saved "+state.selected_color+" / "+state.selected_size+".");});clk("btnCurrency",()=>{showToast("All prices are settled in USD.");});clk("btnHelp",()=>{openModal("Order Help","<p>Warehouse cut-off is 14:00 local time. Reference clock: 2026-12-22 10:00.</p>");});clk("btnGuestInfo",()=>{openModal("Guest Checkout","<p>No account is required to place an order on this demo storefront.</p>");});clk("btnPromoRules",()=>{openModal("Promo Code Rules","<p><strong>TRAIL10</strong>: 10% off $50+. <strong>WINTER15</strong>: 15% off $100+ (valid through Dec 31, 2026). <strong>BUNDLE20</strong> expired Dec 15, 2026.</p>");});clk("btnSizeChart",()=>{openModal("Size Chart (cm)",'<table class="size-table"><thead><tr><th>Size</th><th>Chest</th><th>Sleeve</th></tr></thead><tbody><tr><td>S</td><td>91-96</td><td>81</td></tr><tr><td>M</td><td>97-102</td><td>84</td></tr><tr><td>L</td><td>103-109</td><td>86</td></tr><tr><td>XL</td><td>110-116</td><td>89</td></tr></tbody></table>');});clk("btnCompare").addEventListener("click",()=>{openModal("Compare Midlayers","<p>Merino Trail Quarter-Zip: 200 gsm, 240 g, $84 ($88 XL). Ridge Fleece: 260 gsm, 390 g, $98.</p>");});clk("btnShare",()=>{showToast("Product code "+skuFor(state.selected_color,state.selected_size)+" ready to share.");});clk("btnNotifyRestock",()=>{openModal("Restock Alerts","<p>Moss / L is currently sold out. Next mill shipment arrives in mid-January 2027.</p>");});clk("btnCloseModal",closeModal);clk("modalBackdrop",(e)=>{if(e.target===el("modalBackdrop"))closeModal();});document.querySelectorAll("[data-nav]").forEach((btn)=>{btn.addEventListener("click",()=>{showToast("Category: "+btn.dataset.nav+".");});});document.querySelectorAll(".thumb-btn").forEach((btn)=>{btn.addEventListener("click",()=>{document.querySelectorAll(".thumb-btn").forEach((b)=>b.classList.remove("active"));btn.classList.add("active");el("galleryCaption").textContent=btn.dataset.view;});});document.querySelectorAll(".tab-btn").forEach((btn)=>{btn.addEventListener("click",()=>{document.querySelectorAll(".tab-btn").forEach((b)=>b.classList.remove("active"));btn.classList.add("active");el("tabPanel").textContent=TABS[btn.dataset.tab];});});document.querySelectorAll("[data-addon]").forEach((btn)=>{btn.addEventListener("click",()=>{const parts=btn.dataset.addon.split("|");const sku=parts[0];const color=parts[1];const size=parts[2];const price=parseFloat(parts[3]);const existing=state.cart_items.find((i)=>i.sku===sku);if(existing){existing.qty+=1;}else{state.cart_items.push({sku:sku,color:color,size:size,qty:1,unit_price:price});}state.cart_items.sort((a,b)=>a.sku.localeCompare(b.sku));renderCart();schedulePriceRecalc(true);showToast("Added "+color+" to bag.");});});document.querySelectorAll(".footer-link").forEach((btn)=>{btn.addEventListener("click",()=>{showToast(btn.dataset.footer+" info is on this page.");});});renderVariantControls();renderCart();renderTotalsNow();})();
</script>
</body>
</html>
```

## 3. Expected

```json
{
  "article_id": "SKU-MTQ-402",
  "cart_count": 2,
  "cart_items": [
    {
      "sku": "SKU-MTQ-402-MOSS-XL",
      "color": "Moss",
      "size": "XL",
      "qty": 1,
      "unit_price": 88
    },
    {
      "sku": "SKU-MTQ-402-SLATE-M",
      "color": "Slate",
      "size": "M",
      "qty": 1,
      "unit_price": 84
    }
  ],
  "subtotal": 172,
  "coupon_code": "WINTER15",
  "coupon_status": "applied",
  "discount_amount": 25.8,
  "shipping_method": "priority",
  "shipping_cost": 12.5,
  "shipping_eta": "2026-12-28",
  "total": 158.7,
  "ship_name": "Jordan Ellis",
  "ship_street": "410 Pine Hollow Road",
  "ship_city": "Portland",
  "ship_postal": "97205",
  "form_valid": true,
  "newsletter_subscribed": false,
  "order_placed": true,
  "order_id": "NL-20261222-1042"
}
```

## 4. Near misses

```json
{
  "article_id": "SKU-MTQ-402",
  "cart_count": 2,
  "cart_items": [
    {
      "sku": "SKU-MTQ-402-MOSS-XL",
      "color": "Moss",
      "size": "XL",
      "qty": 1,
      "unit_price": 88
    },
    {
      "sku": "SKU-MTQ-402-SLATE-M",
      "color": "Slate",
      "size": "M",
      "qty": 1,
      "unit_price": 84
    }
  ],
  "subtotal": 172,
  "coupon_code": "WINTER15",
  "coupon_status": "applied",
  "discount_amount": 25.8,
  "shipping_method": "standard",
  "shipping_cost": 6.95,
  "shipping_eta": "2026-12-30",
  "total": 153.15,
  "ship_name": "Jordan Ellis",
  "ship_street": "410 Pine Hollow Road",
  "ship_city": "Portland",
  "ship_postal": "97205",
  "form_valid": true,
  "newsletter_subscribed": false,
  "order_placed": true,
  "order_id": "NL-20261222-1042"
}
```
Picked Standard Parcel because it is cheaper than Priority Two-Day, missing that its December 30 arrival is not before December 29.

```json
{
  "article_id": "SKU-MTQ-402",
  "cart_count": 2,
  "cart_items": [
    {
      "sku": "SKU-MTQ-402-MOSS-XL",
      "color": "Moss",
      "size": "XL",
      "qty": 1,
      "unit_price": 88
    },
    {
      "sku": "SKU-MTQ-402-SLATE-M",
      "color": "Slate",
      "size": "M",
      "qty": 1,
      "unit_price": 84
    }
  ],
  "subtotal": 172,
  "coupon_code": "TRAIL10",
  "coupon_status": "applied",
  "discount_amount": 17.2,
  "shipping_method": "priority",
  "shipping_cost": 12.5,
  "shipping_eta": "2026-12-28",
  "total": 167.3,
  "ship_name": "Jordan Ellis",
  "ship_street": "410 Pine Hollow Road",
  "ship_city": "Portland",
  "ship_postal": "97205",
  "form_valid": true,
  "newsletter_subscribed": false,
  "order_placed": true,
  "order_id": "NL-20261222-1042"
}
```
Copied the TRAIL10 code advertised in the top promo bar instead of entering WINTER15.

```json
{
  "article_id": "SKU-MTQ-402",
  "cart_count": 2,
  "cart_items": [
    {
      "sku": "SKU-MTQ-402-MOSS-XL",
      "color": "Moss",
      "size": "XL",
      "qty": 1,
      "unit_price": 88
    },
    {
      "sku": "SKU-MTQ-402-SLATE-M",
      "color": "Slate",
      "size": "M",
      "qty": 1,
      "unit_price": 84
    }
  ],
  "subtotal": 172,
  "coupon_code": "WINTER15",
  "coupon_status": "applied",
  "discount_amount": 25.8,
  "shipping_method": "overnight",
  "shipping_cost": 24,
  "shipping_eta": "2026-12-24",
  "total": 170.2,
  "ship_name": "Jordan Ellis",
  "ship_street": "410 Pine Hollow Road",
  "ship_city": "Portland",
  "ship_postal": "97205",
  "form_valid": true,
  "newsletter_subscribed": false,
  "order_placed": true,
  "order_id": "NL-20261222-1042"
}
```
Chose Next-Day Air because it arrives before December 29, overlooking that Priority Two-Day also arrives in time for less.

## 5. Shortest way for a person

1. Dismiss the cookie banner at the bottom (click **Essential only** or **Accept all**) so it does not cover the checkout button.
2. With **Slate** and **M** already selected, click **Add to Bag**.
3. Click **Moss**, then click **XL (+$4)**, then click **Add to Bag** (note that Moss / L is sold out and disabled).
4. Enter `WINTER15` in the coupon field and click **Apply**.
5. Select **Priority Two-Day** ($12.50, arrives Dec 28, 2026).
6. Fill in Recipient name `Jordan Ellis`, Street address `410 Pine Hollow Road`, City `Portland`, and Postal code `97205`, moving out of each field so blur validation clears.
7. Wait 700 ms for the total to finish recalculating to **$158.70**, then click **Place Order**.

## 6. Where an AI will fail

- Reading the unit price or order total before the 700 ms recalculation finishes, or clicking **Place Order** while it is temporarily disabled during recalculation.
- Applying **TRAIL10** from the top announcement banner instead of **WINTER15** from the goal.
- Choosing **Standard Parcel** (cheaper, arrives Dec 30) or **Next-Day Air** (faster, more expensive) instead of **Priority Two-Day** (cheapest option before Dec 29).
- Leaving focus inside the postal code field or mis-typing a field and missing the blur-triggered validation error.
- Trying to scroll or click **Place Order** underneath the fixed bottom cookie banner without dismissing it first.
