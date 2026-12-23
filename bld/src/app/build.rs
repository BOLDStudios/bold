// Turns a checked app into one self-contained HTML file.
//
// There is no runtime framework in the output. The compiler works out, for
// every piece of text and every condition, exactly which state it depends on,
// and writes the few lines of JavaScript that update that one DOM node when
// that state changes. An app with no state and one page ships no JavaScript.

use super::icons::{self, drawing};
use super::{install, slug, App, CellKind, El, Options, Theme, View};
use crate::codegen::js::{ident, key, mark, quote, Js, Names};
use crate::ir::{Ek, Ex, Piece, Program, St, Var};
use crate::parser::Type;
use std::cell::Cell;
use std::collections::BTreeSet;
use std::fmt::Write;

const EACH: &str = include_str!("each.js");
const TOAST: &str = include_str!("toast.js");
const MENU: &str = include_str!("menu.js");
const PHOTO: &str = include_str!("photo.js");
const CHART: &str = include_str!("chart.js");
const ROUTE: &str = include_str!("route.js");
const KEYS: &str = include_str!("keys.js");
const PLAY: &str = include_str!("play.js");
const MINI: &str = include_str!("mini.js");
const GALLERY: &str = include_str!("gallery.js");
const FIND: &str = include_str!("find.js");
const SHEET: &str = include_str!("sheet.js");
/// What the data client does more of in an installable app: show what was last
/// seen at once, keep what arrives, and forget it all on signing out.
const KEPT: [(&str, &str); 4] = [
    ("/*FORGET*/", "if(!s)$held.clear();"),
    ("/*KEEP*/", "$held.put(C.n+was,[R,t]);"),
    ("/*HELD*/", "const h=k&&$held.get(C.n+k);if(h&&Array.isArray(h[0])){o.set({...none,value:h[0].flatMap(C.r),total:h[1],more:h[0].length<h[1]});load(1);return 1}"),
    ("/*AGAIN*/", "addEventListener(\"online\",()=>{for(const v of $V)v.again()});"),
];
const REVEAL: &str = include_str!("reveal.js");
/// Runs something when the person scrolls to a place in the page, and again
/// when what that brought in is not enough to push the place out of reach.
const REACHED: &str = "const $reached=(n,f)=>{let t;const o=new IntersectionObserver(([e])=>{clearInterval(t);if(e.isIntersecting){f();t=setInterval(()=>{if(!document.hidden&&n.isConnected)f()},1500)}},{rootMargin:\"0px 0px 600px\"});o.observe(n)};\n";
const HELD: &str = include_str!("held.js");
const INSTALL: &str = include_str!("install.js");
const BASE: &str = include_str!("base.js");
const ONE: &str = include_str!("one.js");
const ONE_START: &str = include_str!("one-start.js");

/// Style rules, each shipped only when one of its elements is used.
const STYLES: &[(&[&str], &str)] = &[
    (&["hero"], ".b-hero{text-align:center;padding:72px 0 56px}.b-hero .b-btn{margin-top:32px}"),
    (&["title"], ".b-title{font-size:clamp(34px,6vw,64px);font-weight:800;letter-spacing:-.02em;line-height:1.08;background:linear-gradient(150deg,var(--text),color-mix(in srgb,var(--text) 55%,var(--accent)));-webkit-background-clip:text;background-clip:text;color:transparent}"),
    (&["subtitle"], ".b-subtitle{margin:18px auto 0;font-size:clamp(15px,2vw,19px);color:var(--dim);max-width:620px;line-height:1.6}"),
    (&["heading", "section"], ".b-heading{font-size:clamp(22px,3vw,30px);font-weight:700;letter-spacing:-.01em;margin:48px 0 20px}.b-page>.b-heading:first-child,.b-page>.b-section:first-child>.b-heading:first-child{margin-top:0}.b-row>.b-heading{margin:0}"),
    (&["text"], ".b-text{color:var(--dim);line-height:1.75;max-width:680px;margin:12px 0}.b-row>.b-text{margin:0}"),
    (&["button", "cta"], ".b-btn{display:inline-flex;align-items:center;justify-content:center;gap:8px;background:linear-gradient(120deg,var(--btn),var(--accent));color:var(--on-accent);font:inherit;font-weight:700;font-size:14px;padding:13px 30px;border:0;border-radius:calc(var(--r)*.67);cursor:pointer;text-decoration:none;letter-spacing:.02em;transition:transform .18s ease,box-shadow .18s ease;box-shadow:0 8px 28px color-mix(in srgb,var(--accent) 30%,transparent)}.b-btn:hover{transform:translateY(-2px);box-shadow:0 14px 36px color-mix(in srgb,var(--accent) 42%,transparent)}.b-btn:active{transform:scale(.97)}.b-btn:disabled{opacity:.45;cursor:not-allowed;transform:none;box-shadow:none}:not(.b-row,.b-col,.b-pop,.b-cell-end,.b-menu)>.b-btn+.b-btn{margin-left:10px}"),
    (&["quiet"], ".b-quiet{background:none;color:var(--dim);border:1px solid color-mix(in srgb,var(--text) 16%,transparent);padding:7px 14px;font-size:13px;font-weight:600;box-shadow:none}.b-quiet:hover{color:var(--text);border-color:var(--accent);box-shadow:none;transform:none}"),
    (&["link"], ".b-link{display:inline-flex;align-items:center;gap:6px;color:var(--accent2);text-decoration:none}.b-link:hover{text-decoration:underline}"),
    (&["grid"], ".b-grid{display:grid;gap:18px;margin:22px 0}@media(max-width:760px){.b-grid{grid-template-columns:1fr!important}}"),
    (&["card"], ".b-card{background:var(--panel);border:1px solid color-mix(in srgb,var(--text) 8%,transparent);border-radius:var(--r);padding:26px;margin:16px 0;transition:transform .2s ease,border-color .2s ease}.b-grid>.b-card,.b-row>.b-card{margin:0}.b-card:hover{transform:translateY(-3px);border-color:color-mix(in srgb,var(--accent) 45%,transparent)}.b-card h3{font-size:17px;margin-bottom:8px}.b-card>p:not([class]){color:var(--dim);font-size:13.5px;line-height:1.6}.b-card.b-card>:last-child{margin-bottom:0}.b-card.b-card>:first-child{margin-top:0}"),
    (&["row"], ".b-row{display:flex;gap:18px;flex-wrap:wrap;align-items:center;margin:22px 0}.b-page>.b-row:first-child{margin-top:0}"),
    (&["stat"], ".b-stat{background:var(--panel);border:1px solid color-mix(in srgb,var(--text) 8%,transparent);border-radius:var(--r);padding:24px 30px;min-width:170px}.b-card .b-stat{background:none;border:0;padding:0;margin:12px 0}.b-stat-num{font-size:34px;font-weight:800;color:var(--accent2);font-variant-numeric:tabular-nums}.b-stat-label{color:var(--dim);font-size:12px;letter-spacing:.08em;margin-top:6px;text-transform:uppercase}@media(max-width:760px){.b-stat{flex:1 1 130px;min-width:0;padding:18px 20px}.b-stat-num{font-size:26px}}"),
    (&["list"], ".b-list{margin:16px 0 16px 20px;color:var(--dim);line-height:2}"),
    (&["cta"], ".b-cta{text-align:center;padding:44px 0}"),
    (&["verse"], ".b-verse{margin:44px auto;max-width:640px;text-align:center;font-size:17px;line-height:1.7;color:var(--dim);font-style:italic;border-top:1px solid color-mix(in srgb,var(--accent) 35%,transparent);border-bottom:1px solid color-mix(in srgb,var(--accent) 35%,transparent);padding:26px 10px}.b-verse cite{display:block;margin-top:10px;font-size:12px;letter-spacing:.14em;color:var(--accent2);font-style:normal;text-transform:uppercase}"),
    (&["image"], ".b-img{display:block;max-width:100%;border-radius:var(--r);margin:20px 0}.b-card .b-img{width:100%;max-height:520px;object-fit:cover;border-radius:calc(var(--r)*.75);margin:12px 0}"),
    (&["input", "area", "select"], ".b-input{flex:1 1 170px;min-width:0;width:100%;background:var(--panel);color:var(--text);font:inherit;font-size:16px;padding:12px 16px;border:1px solid color-mix(in srgb,var(--text) 16%,transparent);border-radius:calc(var(--r)*.67);margin:6px 0}.b-input::placeholder{color:var(--dim)}.b-row>.b-input{width:auto;margin:0}"),
    (&["area"], "textarea.b-input{min-height:110px;resize:vertical;line-height:1.6}"),
    (&["check"], ".b-check{display:inline-flex;align-items:center;gap:10px;cursor:pointer;line-height:1.6}.b-check input{width:18px;height:18px;accent-color:var(--accent)}"),
    (&["select"], ".b-select{appearance:none;flex:0 1 auto;width:auto;cursor:pointer;padding-right:40px;background-image:linear-gradient(45deg,transparent 50%,var(--dim) 50%),linear-gradient(135deg,var(--dim) 50%,transparent 50%);background-position:calc(100% - 20px) 50%,calc(100% - 15px) 50%;background-size:5px 5px;background-repeat:no-repeat}.b-select option{background:var(--panel);color:var(--text)}"),
    (&["column"], ".b-col{display:flex;flex-direction:column;gap:16px;flex:1 1 0;min-width:0;margin:16px 0}.b-row>.b-col{margin:0}.b-col>*,.b-col>.b-row.b-tight{margin-top:0;margin-bottom:0}.b-col>.b-input{flex:none}.b-col.b-tight{gap:8px}"),
    (&["avatar"], ".b-avatar{flex:none;width:44px;height:44px;border-radius:50%;display:inline-grid;place-items:center;background:linear-gradient(140deg,oklch(.62 .15 var(--h,255)),oklch(.47 .15 calc(var(--h,255) + 30)));color:#fff;font-weight:700;font-size:15px;letter-spacing:.02em;object-fit:cover;user-select:none}.b-avatar.b-small{width:30px;height:30px;font-size:11px}.b-hero .b-avatar{width:72px;height:72px;font-size:24px;margin-bottom:18px}"),
    (&["badge"], ".b-badge{display:inline-block;font-size:11.5px;font-weight:650;letter-spacing:.04em;padding:4px 10px;border-radius:99px;color:var(--dim);background:color-mix(in srgb,var(--text) 8%,transparent);white-space:nowrap}.b-badge.b-on{color:var(--on-accent);background:var(--accent)}"),
    (&["divider"], ".b-divider{border:0;border-top:1px solid color-mix(in srgb,var(--text) 10%,transparent);margin:22px 0;width:100%}"),
    (&["style"], ".b-small{font-size:13px}.b-bright{color:var(--text);line-height:1.6}.b-strong{color:var(--text);font-weight:650}.b-center{text-align:center;justify-content:center;align-items:center}.b-spread{justify-content:space-between}.b-end{justify-content:flex-end}.b-tight{gap:8px}.b-row.b-tight{margin:10px 0}.b-top{align-items:flex-start}.b-btn.b-small{padding:8px 16px;font-size:13px}.b-btn.b-plain{background:none;color:var(--dim);border:0;box-shadow:none;padding:8px 12px;font-weight:600;font-size:13px;letter-spacing:0;transition:color .15s,background .15s}.b-btn.b-plain:hover{background:color-mix(in srgb,var(--text) 7%,transparent);color:var(--text);transform:none}.b-btn.b-plain.b-on{color:var(--accent2)}.b-row>.b-btn.b-plain:first-child{margin-left:-12px}.b-btn.b-round.b-round{padding:0}.b-row>.b-btn.b-round.b-round:first-child{margin-left:-6px}.b-round{padding:0;width:40px;height:40px;border-radius:50%}.b-round.b-small{padding:0;width:32px;height:32px}"),
    (&["icon"], ".b-icon{width:1.25em;height:1.25em;flex:none;fill:none;stroke:currentColor;stroke-width:2;stroke-linecap:round;stroke-linejoin:round;vertical-align:-.25em}.b-icon.b-on{color:var(--accent2)}.b-fill.b-on,.b-on>.b-fill{fill:currentColor}.b-icon.b-small{width:1em;height:1em}.b-nav a{display:inline-flex;align-items:center;gap:8px}"),
    (&["dialog"], include_str!("dialog.css")),
    (&["video", "audio"], include_str!("play.css")),
    (&["gallery"], include_str!("gallery.css")),
    (&["search"], include_str!("find.css")),
    (&["reveal"], include_str!("reveal.css")),
    (&["tabs"], ".b-tabs{display:inline-flex;gap:4px;padding:4px;background:var(--panel);border:1px solid color-mix(in srgb,var(--text) 10%,transparent);border-radius:calc(var(--r)*.67);max-width:100%;overflow-x:auto}.b-tab{background:none;border:0;color:var(--dim);font:inherit;font-size:13.5px;font-weight:600;padding:8px 16px;border-radius:calc(var(--r)*.5);cursor:pointer;white-space:nowrap;transition:color .15s,background .15s}.b-tab:hover{color:var(--text)}.b-tab.b-on{background:color-mix(in srgb,var(--accent) 16%,transparent);color:var(--accent2)}"),
    (&["table"], ".b-table{overflow-x:auto;margin:18px 0;border:1px solid color-mix(in srgb,var(--text) 8%,transparent);border-radius:var(--r);background:var(--panel)}.b-table table{width:100%;min-width:calc(var(--cols)*112px);border-collapse:collapse;font-size:14px}.b-table th{text-align:left;font-size:11.5px;letter-spacing:.08em;text-transform:uppercase;color:var(--dim);font-weight:600;padding:14px 18px;border-bottom:1px solid color-mix(in srgb,var(--text) 8%,transparent);white-space:nowrap}.b-table td{padding:13px 18px;border-bottom:1px solid color-mix(in srgb,var(--text) 6%,transparent);vertical-align:middle}.b-table tbody tr:last-child td{border-bottom:0}.b-table tbody tr{transition:background .15s}.b-table tbody tr:hover{background:color-mix(in srgb,var(--text) 4%,transparent)}.b-table tr.b-on td:first-child{color:var(--accent2);font-weight:600}.b-cell-end{text-align:right;white-space:nowrap}.b-cell-end>*{margin:0 0 0 8px;vertical-align:middle}"),
    (&["narrow"], ".b-page.b-narrow.b-narrow{width:min(660px,92vw)}.b-narrow .b-card{padding:20px 22px;margin:12px 0}.b-narrow .b-card:hover{transform:none}"),
    (&["side"], "body.b-side{display:grid;grid-template-columns:232px minmax(0,1fr);grid-template-rows:1fr auto}.b-side .b-brand{grid-row:1/3;flex-direction:column;align-items:stretch;justify-content:flex-start;gap:26px;padding:26px 14px;border-bottom:0;border-right:1px solid color-mix(in srgb,var(--text) 8%,transparent);position:sticky;top:0;height:100vh;background:color-mix(in srgb,var(--panel) 55%,var(--bg))}.b-side .b-brand b{padding:0 12px}.b-side .b-nav{flex-direction:column;gap:4px}.b-side .b-nav a{display:flex;align-items:center;gap:12px;padding:10px 12px;border-radius:calc(var(--r)*.6);font-size:14px;letter-spacing:0;transition:color .15s,background .15s}.b-side .b-nav a:hover{background:color-mix(in srgb,var(--text) 5%,transparent);color:var(--text)}.b-side .b-nav a.on{background:color-mix(in srgb,var(--accent) 14%,transparent);color:var(--accent2)}.b-nav a.on .b-fill{fill:currentColor}.b-side .b-page{grid-column:2;width:min(1100px,100% - 64px);padding-top:40px}.b-side .b-footer{grid-column:2}@media(max-width:760px){body.b-side{display:flex;padding-bottom:70px}.b-side .b-brand{position:static;height:auto;flex-direction:row;justify-content:center;padding:16px;border-right:0;border-bottom:1px solid color-mix(in srgb,var(--text) 8%,transparent)}.b-side .b-nav{position:fixed;left:0;right:0;bottom:0;z-index:5;flex-direction:row;justify-content:space-around;gap:0;padding:8px 6px calc(8px + env(safe-area-inset-bottom));background:var(--panel);border-top:1px solid color-mix(in srgb,var(--text) 10%,transparent)}.b-side .b-nav a{flex-direction:column;gap:4px;font-size:11px;padding:6px 10px}.b-side .b-page{width:92vw;padding-top:28px}}"),
    (&["toast"], "#b-toasts{position:fixed;inset:auto 0 calc(22px + env(safe-area-inset-bottom)) 0;margin:0 auto;border:0;background:none;padding:0 12px;overflow:visible;display:flex;flex-direction:column;align-items:center;gap:10px;pointer-events:none;width:min(520px,100vw)}#b-toasts:not(:popover-open){display:none}.b-toast{pointer-events:auto;display:flex;align-items:center;gap:18px;background:var(--text);color:var(--bg);font-size:14px;line-height:1.45;padding:12px 18px;border-radius:calc(var(--r)*.75);box-shadow:0 14px 44px rgba(0,0,0,.38);animation:b-rise .26s cubic-bezier(.2,.8,.2,1);transition:opacity .18s,transform .18s}.b-toast button{background:none;border:0;font:inherit;font-weight:700;color:inherit;text-decoration:underline;text-underline-offset:3px;cursor:pointer;padding:4px 2px}.b-toast.b-gone{opacity:0;transform:translateY(8px)}@keyframes b-rise{from{opacity:0;transform:translateY(16px)}}@media(max-width:760px){.b-side #b-toasts{bottom:86px}}"),
    (&["skeleton"], ".b-skeleton>div{background:var(--panel);border:1px solid color-mix(in srgb,var(--text) 8%,transparent);border-radius:var(--r);padding:26px;margin:16px 0}.b-skeleton i{display:block;height:12px;border-radius:6px;margin:12px 0;width:92%;background:linear-gradient(90deg,color-mix(in srgb,var(--text) 7%,transparent) 30%,color-mix(in srgb,var(--text) 15%,transparent) 50%,color-mix(in srgb,var(--text) 7%,transparent) 70%) 0/300% 100%;animation:b-shine 1.5s linear infinite}.b-skeleton i:first-child{width:34%;margin-top:0}.b-skeleton i:last-child{width:64%;margin-bottom:0}@keyframes b-shine{from{background-position:100% 0}to{background-position:-50% 0}}"),
    (&["menu"], ".b-menu{display:inline-flex}.b-pop{position:fixed;margin:0;inset:auto;min-width:190px;max-width:calc(100vw - 16px);padding:6px;background:var(--panel);color:var(--text);border:1px solid color-mix(in srgb,var(--text) 13%,transparent);border-radius:calc(var(--r)*.75);box-shadow:0 18px 50px rgba(0,0,0,.35)}.b-pop:popover-open{animation:b-drop .16s cubic-bezier(.2,.8,.2,1)}@keyframes b-drop{from{transform:translateY(-6px) scale(.98)}}.b-pop .b-btn,.b-pop .b-link{display:flex;width:100%;justify-content:flex-start;gap:12px;background:none;box-shadow:none;border:0;color:var(--text);font-weight:500;font-size:14px;letter-spacing:0;padding:10px 12px;border-radius:calc(var(--r)*.5);transform:none;text-decoration:none}.b-pop .b-btn:hover,.b-pop .b-btn:focus-visible,.b-pop .b-link:hover,.b-pop .b-link:focus-visible{background:color-mix(in srgb,var(--text) 8%,transparent);outline:none;box-shadow:none}.b-pop .b-divider{margin:6px 0}.b-pop .b-text{margin:4px 12px;font-size:13px}"),
    (&["photo"], ".b-photo{position:relative;cursor:pointer}.b-photo input{position:absolute;inset:0;opacity:0;cursor:pointer;width:100%;height:100%}.b-photo:focus-within{outline:2px solid var(--accent2);outline-offset:3px}.b-photo:has(input:disabled){opacity:.45}"),
    (&["progress"], ".b-progress{margin:14px 0;flex:1 1 220px}.b-progress>div:first-child{display:flex;justify-content:space-between;gap:16px;font-size:13.5px;margin-bottom:8px}.b-progress span{color:var(--dim)}.b-progress b{font-weight:650;font-variant-numeric:tabular-nums}.b-track{height:8px;border-radius:99px;background:color-mix(in srgb,var(--accent) 20%,transparent);overflow:hidden}.b-track>div{height:100%;border-radius:99px;background:var(--accent);transform-origin:left;transition:width .5s cubic-bezier(.2,.8,.2,1)}"),
    (&["chart"], ".b-chart{margin:20px 0;padding:22px 24px 18px;background:var(--panel);border:1px solid color-mix(in srgb,var(--text) 8%,transparent);border-radius:var(--r);min-width:0;flex:1 1 320px}.b-chart figcaption{font-size:14px;font-weight:650;margin-bottom:16px}.b-row>.b-chart,.b-grid>.b-chart{margin:0}.b-c-box{position:relative;height:236px;outline-offset:6px;touch-action:pan-y}.b-c-grid>div{position:absolute;right:0;left:var(--l);border-top:1px solid color-mix(in srgb,var(--text) 9%,transparent)}.b-c-grid>.b-c-zero{border-color:color-mix(in srgb,var(--text) 22%,transparent)}.b-c-grid span{position:absolute;right:100%;margin-right:10px;top:-.65em;font-size:11.5px;line-height:1.2;color:var(--dim);white-space:nowrap;font-variant-numeric:tabular-nums}.b-c-plot{position:absolute;top:0}.b-c-bar{position:absolute;top:0;bottom:0}.b-c-bar>div{position:absolute;left:50%;translate:-50%;background:var(--accent);border-radius:4px 4px 0 0;transition:height .45s cubic-bezier(.2,.8,.2,1),top .45s cubic-bezier(.2,.8,.2,1),opacity .15s}.b-c-bar>.b-c-neg{border-radius:0 0 4px 4px}.b-c-marks:has(.b-c-hot) .b-c-bar:not(.b-c-hot)>div{opacity:.45}.b-c-marks svg{display:block;overflow:visible}.b-c-line{fill:none;stroke:var(--accent);stroke-width:2;stroke-linejoin:round;stroke-linecap:round}.b-c-area{fill:var(--accent);opacity:.1}.b-c-cross{position:absolute;top:0;bottom:0;border-left:1px solid color-mix(in srgb,var(--text) 26%,transparent)}.b-c-dot{position:absolute;width:12px;height:12px;margin:-6px;border-radius:50%;background:var(--accent);border:2px solid var(--panel)}.b-c-foot{position:absolute;bottom:0;height:18px;font-size:11.5px;color:var(--dim)}.b-c-foot span{position:absolute;translate:-50%;white-space:nowrap}.b-c-foot .b-c-l{translate:-4px}.b-c-foot .b-c-r{translate:calc(-100% + 4px)}.b-c-tip{position:absolute;z-index:2;pointer-events:none;background:var(--text);color:var(--bg);border-radius:8px;padding:7px 11px;font-size:12.5px;white-space:nowrap;display:flex;flex-direction:column;gap:1px;box-shadow:0 8px 26px rgba(0,0,0,.3)}.b-c-tip span{opacity:.72}.b-c-list{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}"),
    (&["linked"], ".b-linked{position:relative;cursor:pointer}.b-linked.b-linked>.b-cover+*{margin-top:0}.b-cover{position:absolute;inset:0;border-radius:inherit}.b-linked button,.b-linked a:not(.b-cover),.b-linked input,.b-linked select,.b-linked textarea,.b-linked .b-menu{position:relative;z-index:1}"),
    (&["glow"], ":root{view-transition-name:none}.b-page{view-transition-name:b-page}.b-page:focus{outline:none}.b-vt .b-page{animation:none}::view-transition{pointer-events:none}::view-transition-group(*){animation-duration:.34s;animation-timing-function:cubic-bezier(.2,.8,.2,1)}::view-transition-old(b-page){animation:b-off .12s ease both}::view-transition-new(b-page){animation:b-on .3s cubic-bezier(.2,.8,.2,1) both}@keyframes b-off{to{opacity:0}}@keyframes b-on{from{opacity:0;transform:translateY(8px)}}"),
    (&["motion"], ".b-in{animation:b-in .28s cubic-bezier(.2,.8,.2,1)}@keyframes b-in{from{opacity:0;transform:translateY(8px)}}.b-out{animation:b-out .16s ease forwards;pointer-events:none}@keyframes b-out{to{opacity:0;transform:scale(.97)}}"),
    (&["active"], ".b-on{border-color:var(--accent)!important}.b-text.b-on,.b-list .b-on,.b-quiet.b-on{color:var(--accent2)}"),
];

/// Which state and which row values an expression reads.
#[derive(Default, Clone)]
struct Reads {
    globals: BTreeSet<usize>,
    row: bool,
    /// Items named by a rule such as `p => p.liked`: reading one of these is
    /// not reading the row.
    named: Vec<usize>,
}

impl Reads {
    fn of(e: &Ex) -> Reads {
        let mut r = Reads::default();
        r.add(e);
        r
    }
    fn add(&mut self, e: &Ex) {
        match &e.kind {
            Ek::Var(Var::Global(g)) => {
                self.globals.insert(*g);
            }
            Ek::Var(Var::Local(i)) => self.row = self.row || !self.named.contains(i),
            Ek::Query(_, list, item, rule) => {
                self.add(list);
                self.named.push(*item);
                self.add(rule);
                self.named.pop();
            }
            Ek::Neg(a) | Ek::Not(a) | Ek::Print(a) | Ek::Field(a, _) => self.add(a),
            Ek::Bin(_, a, b) | Ek::Index(a, b) => {
                self.add(a);
                self.add(b);
            }
            Ek::Call(_, args) | Ek::Action(_, args) | Ek::Host(_, args) | Ek::List(args) => args.iter().for_each(|a| self.add(a)),
            Ek::Struct(_, fields) => fields.iter().for_each(|f| self.add(&f.1)),
            Ek::Method(_, a, args) => {
                self.add(a);
                args.iter().for_each(|a| self.add(a));
            }
            Ek::Template(parts) => {
                for p in parts {
                    if let Piece::Value(v) = p {
                        self.add(v);
                    }
                }
            }
            Ek::Int(_) | Ek::Float(_) | Ek::Str(_) | Ek::Bool(_) | Ek::Incoming => {}
        }
    }
    /// The test that says "something this reads has changed", or None when it
    /// never can.
    fn changed(&self) -> Option<String> {
        let mut parts = dirty(&self.globals);
        if self.row {
            parts.insert(0, "c".into());
        }
        if parts.is_empty() { None } else { Some(parts.join("||")) }
    }
}

fn dirty(globals: &BTreeSet<usize>) -> Vec<String> {
    let mut words: Vec<(usize, u32)> = Vec::new();
    for g in globals {
        match words.last_mut() {
            Some((w, m)) if *w == g / 30 => *m |= 1 << (g % 30),
            _ => words.push((g / 30, 1 << (g % 30))),
        }
    }
    words.iter().map(|(w, m)| format!("$d{}&{}", w, m)).collect()
}

/// One stretch of HTML plus the code that finds and updates its live nodes.
struct Block {
    html: String,
    /// Child positions from the block's root down to the open element.
    path: Vec<usize>,
    counts: Vec<usize>,
    /// Live nodes: position and variable name.
    nodes: Vec<(Vec<usize>, String)>,
    init: String,
    update: String,
    reads: BTreeSet<usize>,
    /// True if any root-level child adds or removes nodes of its own.
    loose_start: bool,
}

struct Builder<'a> {
    js: &'a Js<'a>,
    names: &'a Names,
    templates: String,
    ids: Cell<usize>,
    used: BTreeSet<&'static str>,
    /// The icons the app uses, so only those are shipped.
    icons: BTreeSet<&'static str>,
    uses_each: bool,
    /// True while filling a gallery, whose pictures are buttons.
    gallery: bool,
}

impl Block {
    fn new() -> Block {
        Block {
            html: String::new(),
            path: vec![],
            counts: vec![0],
            nodes: vec![],
            init: String::new(),
            update: String::new(),
            reads: BTreeSet::new(),
            loose_start: false,
        }
    }
    fn open(&mut self, tag: &str, attrs: &str) {
        let _ = write!(self.html, "<{}{}>", tag, attrs);
        self.enter();
    }
    fn enter(&mut self) {
        let n = self.counts.last_mut().expect("never empty");
        self.path.push(*n);
        *n += 1;
        self.counts.push(0);
    }
    fn close(&mut self, tag: &str) {
        if !tag.is_empty() {
            let _ = write!(self.html, "</{}>", tag);
        }
        self.path.pop();
        self.counts.pop();
    }
    fn code(&mut self, reads: &Reads, first: &str, again: &str) {
        self.init.push_str(first);
        self.reads.extend(&reads.globals);
        if let Some(c) = reads.changed() {
            let _ = write!(self.update, "if({}){{{}}}", c, again);
        }
    }
}

/// A piece of the runtime without its comments.
fn lean(code: &str) -> String {
    code.lines().filter(|l| !l.starts_with("//")).flat_map(|l| [l, "\n"]).collect()
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Web, mail, phone, in-page and relative addresses. Never script addresses.
pub fn safe_url(u: &str) -> bool {
    let l = u.to_ascii_lowercase();
    if ["http:", "https:", "mailto:", "tel:", "data:image/"].iter().any(|p| l.starts_with(p)) {
        return true;
    }
    match (l.find(':'), l.find(['/', '?', '#'])) {
        (None, _) => true,
        (Some(colon), Some(slash)) => slash < colon,
        _ => false,
    }
}

impl<'a> Builder<'a> {
    fn id(&self, prefix: &str) -> String {
        self.ids.set(self.ids.get() + 1);
        format!("{}{}", prefix, self.ids.get())
    }

    /// The variable for the element that is open right now (or a child of it).
    fn node(&self, b: &mut Block, child: Option<usize>) -> String {
        let mut path = b.path.clone();
        path.extend(child);
        if let Some(n) = b.nodes.iter().find(|n| n.0 == path) {
            return n.1.clone();
        }
        let name = self.id("n");
        b.nodes.push((path, name.clone()));
        name
    }

    /// Keep something equal to an expression. `apply` receives the new value.
    fn follow(&self, b: &mut Block, e: &Ex, apply: &dyn Fn(&str) -> String) {
        let x = self.js.look(e, self.names);
        let reads = Reads::of(e);
        if reads.changed().is_none() {
            b.code(&reads, &format!("{};", apply(&x)), "");
            return;
        }
        let v = self.id("v");
        b.code(
            &reads,
            &format!("let {v}={x};{};", apply(&v)),
            &format!("const x={x};if(x!=={v}){};", apply(&format!("{v}=x"))),
        );
    }

    /// Text as the only child of the element that is open.
    fn text(&self, b: &mut Block, e: &Ex) {
        self.text_with(b, e, "", "")
    }

    fn text_with(&self, b: &mut Block, e: &Ex, before: &str, after: &str) {
        let at = *b.counts.last().expect("never empty");
        *b.counts.last_mut().expect("never empty") += 1;
        if let Ek::Str(s) = &e.kind {
            let s = format!("{}{}{}", before, s, after);
            b.html.push_str(&if s.is_empty() { " ".into() } else { esc(&s) });
            return;
        }
        // A space holds the text node's place until the script fills it.
        b.html.push(' ');
        let n = self.node(b, Some(at));
        if before.is_empty() && after.is_empty() {
            self.follow(b, e, &|v| format!("{n}.nodeValue={v}"));
        } else {
            let (p, q) = (quote(before), quote(after));
            self.follow(b, e, &|v| format!("{n}.nodeValue={p}+({v})+{q}"));
        }
    }

    fn handler(&self, st: &St) -> String {
        format!("try{{{}}}finally{{$F()}}", self.js.handler(st, self.names))
    }

    fn views(&mut self, views: &[View], b: &mut Block) {
        for v in views {
            match v {
                View::El(el) => self.element(el, b),
                View::If(branches) => self.branches(branches, b),
                View::Each { var, index, list, key, view } => self.each(*var, *index, list, key.as_ref(), view, b),
            }
        }
    }

    /// A comment that marks where changing content goes.
    fn anchor(&self, b: &mut Block) -> String {
        if b.path.is_empty() && b.counts[0] == 0 {
            b.loose_start = true;
        }
        let at = *b.counts.last().expect("never empty");
        *b.counts.last_mut().expect("never empty") += 1;
        b.html.push_str("<!---->");
        self.node(b, Some(at))
    }

    fn branches(&mut self, branches: &[(Option<Ex>, Vec<View>)], b: &mut Block) {
        let a = self.anchor(b);
        let (make, now, which, set) = (self.id("m"), self.id("b"), self.id("k"), self.id("g"));
        let mut reads = Reads::default();
        let mut pick = String::new();
        let mut factories = Vec::new();
        for (i, (cond, view)) in branches.iter().enumerate() {
            match cond {
                Some(c) => {
                    reads.add(c);
                    let _ = write!(pick, "{}?{}:", self.js.look(c, self.names), i);
                }
                None => {
                    let _ = write!(pick, "{}", i);
                }
            }
            let mut inner = Block::new();
            self.views(view, &mut inner);
            b.reads.extend(&inner.reads);
            let (setup, _) = self.instance(&inner);
            factories.push(format!(
                "a=>{{const w=$L;$L=0;{setup}{}a.before(r);$L=w;$in(f,l);return{{x(){{for(let n=f;;){{const x=n.nextSibling;n.remove();if(n===l)break;n=x}}}},u(c){{{}}}}}}}",
                inner.init, inner.update
            ));
        }
        if branches.last().is_some_and(|l| l.0.is_some()) {
            pick.push_str("-1");
        }
        let _ = write!(
            b.init,
            "const {make}=[{}];let {now}=null,{which}=-1;const {set}=c=>{{const k={pick};if(k!=={which}){{if({now}){now}.x();{which}=k;{now}=k<0?null:{make}[k]({a})}}else if({now}){now}.u(c)}};{set}(1);",
            factories.join(",")
        );
        b.reads.extend(&reads.globals);
        match reads.changed() {
            Some(c) => {
                let _ = write!(b.update, "if({c}){set}(c);else if({now}){now}.u(c);");
            }
            None => {
                let _ = write!(b.update, "if({now}){now}.u(c);");
            }
        }
    }

    fn each(&mut self, var: usize, index: Option<usize>, list: &Ex, key: Option<&Ex>, view: &[View], b: &mut Block) {
        self.uses_each = true;
        let a = self.anchor(b);
        let mut inner = Block::new();
        self.views(view, &mut inner);
        let (setup, _) = self.instance(&inner);
        let v = self.names.get(var).to_string();
        let i = index.map_or("$i0".to_string(), |i| self.names.get(i).to_string());
        let key = key.map_or("null".into(), |k| format!("({v},{i})=>{}", self.js.look(k, self.names)));
        let e = self.id("e");
        let x = self.js.look(list, self.names);
        let _ = write!(
            b.init,
            "const {e}=$each({a},{key},({v},{i})=>{{{setup}{}return{{f:r,a:f,z:l,u(v,i,c){{{v}=v;{i}=i;{}}}}}}},{});{e}({x},0,0);",
            inner.init,
            inner.update,
            index.is_some()
        );
        let inside = dirty(&inner.reads);
        let mut rows = vec!["c".to_string()];
        rows.extend(inside);
        let rows = rows.join("||");
        let reads = Reads::of(list);
        b.reads.extend(&reads.globals);
        b.reads.extend(&inner.reads);
        match reads.changed() {
            Some(c) => {
                let _ = write!(b.update, "if({c}){e}({x},{rows},c);else if({rows}){e}.r(c);");
            }
            None => {
                let _ = write!(b.update, "if({rows}){e}.r(c);");
            }
        }
    }

    /// Code that stamps out a copy of a block: `r` is what to insert, `f` and
    /// `l` its first and last nodes.
    fn instance(&mut self, b: &Block) -> (String, bool) {
        let t = self.id("T");
        let mut html = b.html.clone();
        let mut nodes = b.nodes.clone();
        if b.loose_start || b.counts[0] == 0 {
            html.insert_str(0, "<!---->");
            for n in &mut nodes {
                n.0[0] += 1;
            }
        }
        let single = b.counts[0] == 1 && !b.loose_start;
        let first = if single { ".firstChild" } else { "" };
        let _ = writeln!(self.templates, "const {t}=$t({}){first};", quote(&html));
        let mut s = format!("const r={t}.cloneNode(true)");
        if single {
            for n in &mut nodes {
                // The root element is `r` itself.
                n.0.remove(0);
            }
            s.push_str(&self.find(&nodes));
            s.push_str(",f=r,l=r;");
        } else {
            s.push_str(&self.find(&nodes));
            s.push_str(",f=r.firstChild,l=r.lastChild;");
        }
        (s, single)
    }

    /// `,n1=r.firstChild,n2=n1.nextSibling...` for every live node.
    fn find(&self, nodes: &[(Vec<usize>, String)]) -> String {
        let mut known: Vec<(Vec<usize>, String)> = vec![(vec![], "r".into())];
        let mut sorted: Vec<&(Vec<usize>, String)> = nodes.iter().collect();
        sorted.sort();
        let mut out = String::new();
        for (path, name) in sorted {
            if path.is_empty() {
                let _ = write!(out, ",{name}=r");
                known.push((vec![], name.clone()));
                continue;
            }
            for depth in 1..=path.len() {
                let p = &path[..depth];
                let full = depth == path.len();
                if !full && known.iter().any(|k| k.0 == p) {
                    continue;
                }
                let (parent, at) = (&p[..depth - 1], p[depth - 1]);
                // Step sideways from the nearest earlier sibling, else down.
                let near = known
                    .iter()
                    .filter(|k| k.0.len() == depth && k.0[..depth - 1] == *parent && k.0[depth - 1] < at)
                    .max_by_key(|k| k.0[depth - 1]);
                let from = match near {
                    Some(k) => format!("{}{}", k.1, ".nextSibling".repeat(at - k.0[depth - 1])),
                    None => {
                        let up = known.iter().find(|k| k.0 == *parent).expect("parents come first");
                        format!("{}.firstChild{}", up.1, ".nextSibling".repeat(at))
                    }
                };
                let var = if full { name.clone() } else { self.id("n") };
                let _ = write!(out, ",{var}={from}");
                known.push((p.to_vec(), var));
            }
        }
        out
    }

    fn active(&mut self, el: &El, b: &mut Block) {
        if let Some(a) = &el.active {
            self.used.insert("active");
            let n = self.node(b, None);
            self.follow(b, a, &|v| format!("{n}.classList.toggle(\"b-on\",{v})"));
        }
    }

    fn disabled(&self, el: &El, b: &mut Block) {
        if let Some(d) = &el.disabled {
            let n = self.node(b, None);
            self.follow(b, d, &|v| format!("{n}.disabled={v}"));
        }
    }

    /// An attribute that may change, set now if it is fixed.
    fn attr(&self, name: &str, e: &Ex) -> String {
        match &e.kind {
            Ek::Str(s) => format!(" {}=\"{}\"", name, esc(s)),
            _ => String::new(),
        }
    }

    fn maybe(&self, name: &str, e: Option<&Ex>) -> String {
        e.map_or(String::new(), |e| self.attr(name, e))
    }

    fn live_attr(&self, b: &mut Block, name: &str, e: &Ex, url: bool) {
        if matches!(e.kind, Ek::Str(_)) {
            return;
        }
        let n = self.node(b, None);
        // An address of the app's own pages is safe as it is.
        let own = matches!(&e.kind, Ek::Template(p) if matches!(p.first(), Some(Piece::Text(t)) if t.starts_with('#')));
        let wrap = if url && !own { self.js.need("$url") } else { "" };
        self.follow(b, e, &|v| format!("{n}.setAttribute(\"{name}\",{wrap}({v}))"));
    }

    /// The class attribute: the element's own class, then its style words.
    fn class(&mut self, el: &El, base: &str) -> String {
        let mut out = format!(" class=\"{base}");
        if el.quiet {
            self.used.insert("quiet");
            out.push_str(" b-quiet");
        }
        for word in el.styles.iter().filter(|w| !matches!(**w, "secret" | "bars" | "trend" | "auto" | "loop")) {
            self.used.insert(if *word == "reveal" { "reveal" } else { "style" });
            out.push_str(" b-");
            out.push_str(word);
        }
        if el.href.is_some() && matches!(el.kind, "card" | "row") {
            self.used.insert("linked");
            out.push_str(" b-linked");
        }
        out.push('"');
        // The same thing on two pages moves from one place to the other.
        if let Some(Ex { kind: Ek::Str(name), .. }) = &el.same {
            let _ = write!(out, " data-as=\"{}\"", esc(name));
        }
        out
    }

    /// What `as` names, when it changes, and the link that covers a whole card.
    fn extras(&mut self, el: &El, b: &mut Block) {
        if el.styles.contains(&"reveal") {
            let n = self.node(b, None);
            let _ = write!(b.init, "$reveal({n});");
        }
        if let Some(same) = &el.same {
            self.live_attr(b, "data-as", same, false);
        }
        if let (Some(href), "card" | "row") = (&el.href, el.kind) {
            let label = el.texts.first().cloned().unwrap_or(Ex { ty: Type::Str, line: href.line, kind: Ek::Str("Open".into()) });
            b.open("a", &format!(" class=\"b-cover\"{}{}", self.attr("href", href), self.attr("aria-label", &label)));
            self.live_attr(b, "href", href, true);
            self.live_attr(b, "aria-label", &label, false);
            b.close("a");
        }
    }

    /// A built-in icon, drawn once in the page and pointed to from here.
    fn svg(&mut self, b: &mut Block, name: &'static str) {
        self.icons.insert(name);
        self.used.insert("icon");
        b.open("svg", &format!(" class=\"{}\" aria-hidden=\"true\"", icons::class(name)));
        let _ = write!(b.html, "<use href=\"#i-{name}\"/>");
        b.close("svg");
    }

    fn clickable(&mut self, el: &El, class: &str, b: &mut Block) {
        let class = self.class(el, class);
        // A round button shows only its icon, so its words go where screen
        // readers and a hovering pointer find them.
        let round = el.styles.contains(&"round");
        let words = &el.texts[0];
        let class = if round { format!("{class}{}{}", self.attr("aria-label", words), self.attr("title", words)) } else { class };
        if let Some(st) = &el.action {
            b.open("button", &format!(" type=\"button\"{class}"));
            let n = self.node(b, None);
            let _ = write!(b.init, "{n}.onclick=()=>{{{}}};", self.handler(st));
            self.disabled(el, b);
        } else {
            let href = el.href.as_ref().expect("checked");
            b.open("a", &format!("{class}{}", self.attr("href", href)));
            self.live_attr(b, "href", href, true);
        }
        self.active(el, b);
        if let Some(icon) = el.icon {
            self.svg(b, icon);
        }
        if round {
            self.live_attr(b, "aria-label", words, false);
            self.live_attr(b, "title", words, false);
        } else {
            self.text(b, words);
        }
        b.close(if el.action.is_some() { "button" } else { "a" });
    }

    fn element(&mut self, el: &El, b: &mut Block) {
        self.used.insert(el.kind);
        let simple = |tag: &'static str, class: &'static str| (tag, class);
        match el.kind {
            "title" | "subtitle" | "heading" | "text" => {
                let (tag, class) = match el.kind {
                    "title" => simple("h1", "b-title"),
                    "subtitle" => simple("p", "b-subtitle"),
                    "heading" => simple("h2", "b-heading"),
                    _ => simple("p", "b-text"),
                };
                let class = self.class(el, class);
                b.open(tag, &class);
                self.active(el, b);
                self.extras(el, b);
                self.text(b, &el.texts[0]);
                b.close(tag);
            }
            "hero" | "row" | "column" | "section" => {
                let (tag, class) = match el.kind {
                    "hero" => simple("header", "b-hero"),
                    "row" => simple("div", "b-row"),
                    "column" => simple("div", "b-col"),
                    _ => simple("section", "b-section"),
                };
                let class = self.class(el, class);
                b.open(tag, &class);
                self.active(el, b);
                self.extras(el, b);
                if let Some(t) = el.texts.first() {
                    b.open("h2", " class=\"b-heading\"");
                    self.text(b, t);
                    b.close("h2");
                }
                self.views(&el.view, b);
                b.close(tag);
            }
            "grid" => {
                let cols = el.number.unwrap_or(3);
                let class = self.class(el, "b-grid");
                b.open("div", &format!("{class} style=\"grid-template-columns:repeat({cols},1fr)\""));
                self.extras(el, b);
                self.views(&el.view, b);
                b.close("div");
            }
            "card" => {
                let class = self.class(el, "b-card");
                b.open("div", &class);
                self.active(el, b);
                self.extras(el, b);
                for (t, tag) in el.texts.iter().zip(["h3", "p"]) {
                    b.open(tag, "");
                    self.text(b, t);
                    b.close(tag);
                }
                self.views(&el.view, b);
                b.close("div");
            }
            "list" => {
                let class = self.class(el, "b-list");
                b.open("ul", &class);
                self.extras(el, b);
                self.views(&el.view, b);
                b.close("ul");
            }
            "item" => {
                b.open("li", "");
                self.active(el, b);
                if el.texts.len() > 1 {
                    b.open("b", "");
                    self.text(b, &el.texts[0]);
                    b.close("b");
                    self.text_with(b, &el.texts[1], " ", " ");
                } else {
                    self.text(b, &el.texts[0]);
                }
                self.views(&el.view, b);
                b.close("li");
            }
            "stat" => {
                let class = self.class(el, "b-stat");
                b.open("div", &class);
                self.extras(el, b);
                b.open("div", " class=\"b-stat-num\"");
                self.text(b, &el.texts[1]);
                b.close("div");
                b.open("div", " class=\"b-stat-label\"");
                self.text(b, &el.texts[0]);
                b.close("div");
                b.close("div");
            }
            "verse" => {
                let class = self.class(el, "b-verse");
                b.open("blockquote", &class);
                self.extras(el, b);
                self.text_with(b, &el.texts[0], "\u{201c}", "\u{201d}");
                if let Some(r) = el.texts.get(1) {
                    b.open("cite", "");
                    self.text(b, r);
                    b.close("cite");
                }
                b.close("blockquote");
            }
            "image" => {
                // In a gallery a picture opens to fill the screen.
                let button = std::mem::take(&mut self.gallery);
                if button {
                    b.open("button", " type=\"button\"");
                }
                let attrs = format!(
                    "{} loading=\"lazy\"{}{}",
                    self.class(el, "b-img"),
                    self.attr("src", &el.texts[0]),
                    self.attr("alt", &el.texts[1])
                );
                b.open("img", &attrs);
                self.live_attr(b, "src", &el.texts[0], true);
                self.live_attr(b, "alt", &el.texts[1], false);
                self.extras(el, b);
                b.close("");
                if button {
                    b.close("button");
                    self.gallery = true;
                }
            }
            "video" | "audio" => {
                let video = el.kind == "video";
                for icon in ["play", "pause", "replay"] {
                    self.icons.insert(icon);
                }
                self.used.insert("icon");
                let (address, title) = (&el.texts[0], &el.texts[1]);
                let class = self.class(el, if video { "b-video" } else { "b-audio" });
                let (art, by) = (el.poster.as_ref(), el.texts.get(2));
                b.open("div", &format!("{class} role=\"group\"{}{}{}", self.attr("aria-label", title), self.maybe("data-art", art), self.maybe("data-by", by)));
                self.live_attr(b, "aria-label", title, false);
                for (name, e) in [("data-art", art), ("data-by", by)] {
                    if let Some(e) = e {
                        self.live_attr(b, name, e, name == "data-art");
                    }
                }
                let n = self.node(b, None);
                self.extras(el, b);
                let has = |w: &str| el.styles.iter().any(|s| *s == w);
                let again = if has("loop") { " loop" } else { "" };
                if video {
                    for icon in ["volume", "volume-off", "expand"] {
                        self.icons.insert(icon);
                    }
                    b.open("video", &format!(" playsinline preload=\"none\"{again}{}{}", self.attr("src", address), self.maybe("poster", art)));
                    self.live_attr(b, "src", address, true);
                    if let Some(art) = art {
                        self.live_attr(b, "poster", art, true);
                    }
                } else {
                    self.icons.extend(["music", "x"]);
                    if let Some(art) = art {
                        b.open("img", &format!(" class=\"b-a-art\" alt=\"\" loading=\"lazy\"{}", self.attr("src", art)));
                        self.live_attr(b, "src", art, true);
                        b.close("");
                    } else {
                        b.open("span", " class=\"b-a-art\"");
                        self.svg(b, "music");
                        b.close("span");
                    }
                    b.open("div", " class=\"b-a-name\"");
                    b.open("b", "");
                    self.text(b, title);
                    b.close("b");
                    if let Some(by) = by {
                        b.open("span", "");
                        self.text(b, by);
                        b.close("span");
                    }
                    b.close("div");
                    b.open("audio", &format!(" preload=\"none\"{again}{}", self.attr("src", address)));
                    self.live_attr(b, "src", address, true);
                }
                let m = self.node(b, None);
                if let Some(words) = &el.captions {
                    self.icons.insert("captions");
                    b.open("track", &format!(" kind=\"captions\" label=\"Captions\"{}", self.attr("src", words)));
                    self.live_attr(b, "src", words, true);
                    b.close("");
                }
                b.close(el.kind);
                if video {
                    b.open("div", " class=\"b-v-name\" aria-hidden=\"true\"");
                    self.text(b, title);
                    b.close("div");
                }
                let _ = write!(b.init, "$play({n},{m},{});", has("auto") as u8);
                b.close("div");
            }
            "gallery" => {
                self.icons.extend(["x", "arrow-left", "arrow-right"]);
                self.used.extend(["icon", "image"]);
                let class = self.class(el, "b-gallery");
                b.open("div", &class);
                self.extras(el, b);
                let n = self.node(b, None);
                let was = std::mem::replace(&mut self.gallery, true);
                self.views(&el.view, b);
                self.gallery = was;
                b.close("div");
                let _ = write!(b.init, "$gallery({n},{});", el.number.unwrap_or(0));
            }
            "reached" => {
                b.open("div", " style=\"height:1px\" aria-hidden=\"true\"");
                let n = self.node(b, None);
                let _ = write!(b.init, "$reached({n},()=>{{{}}});", self.handler(el.action.as_ref().expect("checked")));
                b.close("div");
            }
            "search" => {
                // The words on the button, and the ones where people type.
                let (label, hint) = (&el.texts[0], el.texts.last().expect("checked"));
                let list = self.id("b-f");
                b.open("button", &format!(" type=\"button\" class=\"b-find\" aria-haspopup=\"dialog\"{}", self.attr("aria-label", label)));
                self.live_attr(b, "aria-label", label, false);
                let button = self.node(b, None);
                self.svg(b, "search");
                b.open("span", "");
                self.text(b, label);
                b.close("span");
                b.open("kbd", " aria-hidden=\"true\"");
                b.close("kbd");
                b.close("button");
                b.open("dialog", &format!(" class=\"b-palette\"{}", self.attr("aria-label", label)));
                self.live_attr(b, "aria-label", label, false);
                let box_ = self.node(b, None);
                b.open("div", " class=\"b-q\"");
                self.svg(b, "search");
                b.open(
                    "input",
                    &format!(" type=\"search\" role=\"combobox\" aria-expanded=\"true\" aria-autocomplete=\"list\" aria-controls=\"{list}\" autocomplete=\"off\" autocapitalize=\"off\" spellcheck=\"false\" enterkeyhint=\"go\"{}{}", self.attr("placeholder", hint), self.attr("aria-label", hint)),
                );
                self.live_attr(b, "placeholder", hint, false);
                self.live_attr(b, "aria-label", hint, false);
                let field = self.node(b, None);
                b.close("");
                b.open("button", " type=\"button\" aria-label=\"Close\"");
                b.open("kbd", "");
                b.html.push_str("Esc");
                b.close("kbd");
                self.svg(b, "x");
                b.close("button");
                b.close("div");
                b.open("div", &format!(" class=\"b-results\" role=\"listbox\" id=\"{list}\"{}", self.attr("aria-label", label)));
                self.live_attr(b, "aria-label", label, false);
                let results = self.node(b, None);
                self.views(&el.view, b);
                b.close("div");
                b.open("p", " class=\"b-none\" role=\"status\" hidden");
                let none = self.node(b, None);
                b.html.push_str("Nothing found. Try fewer letters or another word.");
                b.close("p");
                b.close("dialog");
                let _ = write!(b.init, "$search({button},{box_},{field},{results},{none});");
            }
            "result" => {
                let tag = if let Some(st) = &el.action {
                    b.open("button", " type=\"button\" class=\"b-result\" role=\"option\" tabindex=\"-1\"");
                    let n = self.node(b, None);
                    let _ = write!(b.init, "{n}.onclick=()=>{{{}}};", self.handler(st));
                    "button"
                } else {
                    let href = el.href.as_ref().expect("checked");
                    b.open("a", &format!(" class=\"b-result\" role=\"option\" tabindex=\"-1\"{}", self.attr("href", href)));
                    self.live_attr(b, "href", href, true);
                    "a"
                };
                // In front: its icon, or what is under it, such as an avatar.
                if let Some(icon) = el.icon.or(if el.view.is_empty() { icons::find("search") } else { None }) {
                    self.svg(b, icon);
                }
                self.views(&el.view, b);
                b.open("span", "");
                for (t, tag) in el.texts.iter().zip(["b", "small"]) {
                    b.open(tag, "");
                    self.text(b, t);
                    b.close(tag);
                }
                b.close("span");
                b.close(tag);
            }
            "spacer" => {
                b.open("div", &format!(" style=\"height:{}px\"", el.number.unwrap_or(40)));
                b.close("div");
            }
            "button" | "link" => {
                let class = if el.kind == "button" { "b-btn" } else { "b-link" };
                self.clickable(el, class, b);
            }
            "cta" => {
                b.open("div", " class=\"b-cta\"");
                self.clickable(el, "b-btn", b);
                b.close("div");
            }
            "input" | "area" => {
                let (read, write) = el.bind.as_ref().expect("checked");
                let label = &el.texts[0];
                let tag = if el.kind == "input" { "input" } else { "textarea" };
                // A secret is typed unseen, and the browser may offer to fill it in.
                let named = if let Ek::Str(l) = &label.kind { l.to_lowercase() } else { String::new() };
                let kind = if el.styles.contains(&"secret") {
                    if named.contains("new") || named.contains("choose") || named.contains("create") {
                        " type=\"password\" autocomplete=\"new-password\""
                    } else {
                        " type=\"password\" autocomplete=\"current-password\""
                    }
                } else if el.kind == "area" {
                    ""
                } else if named == "email" || named.starts_with("email ") || named.ends_with(" email") {
                    " type=\"email\" autocomplete=\"email\""
                } else if named == "your name" {
                    " autocomplete=\"name\""
                } else if named.contains("code from") {
                    " inputmode=\"numeric\" autocomplete=\"one-time-code\""
                } else {
                    ""
                };
                let attrs =
                    format!(" class=\"b-input\"{kind}{}{}", self.attr("placeholder", label), self.attr("aria-label", label));
                b.open(tag, &attrs);
                self.live_attr(b, "placeholder", label, false);
                self.live_attr(b, "aria-label", label, false);
                let n = self.node(b, None);
                let reads = Reads::of(read);
                let x = self.js.look(read, self.names);
                b.code(&reads, &format!("{n}.value={x};"), &format!("const x={x};if({n}.value!==x){n}.value=x;"));
                let _ = write!(b.init, "{n}.oninput=()=>{{const $in={n}.value;{}}};", self.handler(write));
                if let Some(st) = &el.action {
                    let _ = write!(
                        b.init,
                        "{n}.onkeydown=k=>{{if(k.key===\"Enter\"&&!k.isComposing){{k.preventDefault();{}}}}};",
                        self.handler(st)
                    );
                }
                self.disabled(el, b);
                b.close(if tag == "textarea" { tag } else { "" });
            }
            "avatar" => {
                let class = self.class(el, "b-avatar");
                if let Some(picture) = el.texts.get(1) {
                    let attrs = format!("{class} loading=\"lazy\"{}{}", self.attr("src", picture), self.attr("alt", &el.texts[0]));
                    b.open("img", &attrs);
                    self.live_attr(b, "src", picture, true);
                    self.live_attr(b, "alt", &el.texts[0], false);
                    self.extras(el, b);
                    b.close("");
                } else {
                    // Initials stand in for a picture, so screen readers skip them.
                    let hue = if let Ek::Str(name) = &el.texts[0].kind { format!(" style=\"--h:{}\"", hue(name)) } else { String::new() };
                    b.open("span", &format!("{class} aria-hidden=\"true\"{hue}"));
                    self.extras(el, b);
                    if hue.is_empty() {
                        let n = self.node(b, None);
                        let hue = self.js.need("$hue");
                        self.follow(b, &el.texts[0], &|v| format!("{n}.style.setProperty(\"--h\",{hue}({v}))"));
                    }
                    let at = *b.counts.last().expect("never empty");
                    *b.counts.last_mut().expect("never empty") += 1;
                    if let Ek::Str(name) = &el.texts[0].kind {
                        let short = initials(name);
                        b.html.push_str(&if short.is_empty() { " ".into() } else { esc(&short) });
                    } else {
                        b.html.push(' ');
                        let n = self.node(b, Some(at));
                        let ini = self.js.need("$ini");
                        self.follow(b, &el.texts[0], &|v| format!("{n}.nodeValue={ini}({v})"));
                    }
                    b.close("span");
                }
            }
            "badge" => {
                let class = self.class(el, "b-badge");
                b.open("span", &class);
                self.active(el, b);
                self.extras(el, b);
                self.text(b, &el.texts[0]);
                b.close("span");
            }
            "icon" => {
                let name = el.icon.expect("checked");
                let class = self.class(el, icons::class(name));
                self.icons.insert(name);
                b.open("svg", &format!("{class} aria-hidden=\"true\""));
                self.active(el, b);
                let _ = write!(b.html, "<use href=\"#i-{name}\"/>");
                b.close("svg");
            }
            "dialog" => {
                let (read, write) = el.bind.as_ref().expect("checked");
                let title = &el.texts[0];
                b.open("dialog", &format!(" class=\"b-dialog\"{}", self.attr("aria-label", title)));
                self.live_attr(b, "aria-label", title, false);
                let n = self.node(b, None);
                b.open("div", " class=\"b-dialog-head\"");
                let head = self.node(b, None);
                b.open("h3", "");
                self.text(b, &el.texts[0]);
                b.close("h3");
                for used in ["button", "quiet", "style"] {
                    self.used.insert(used);
                }
                b.open("button", " type=\"button\" class=\"b-btn b-quiet b-round b-small\" aria-label=\"Close\"");
                let close = self.node(b, None);
                self.svg(b, "x");
                b.close("button");
                b.close("div");
                self.views(&el.view, b);
                b.close("dialog");
                // Open and closed follow the state. Escape, the close button
                // and a click outside all close it, which sets the state.
                let (x, show) = (self.js.look(read, self.names), self.id("o"));
                let _ = write!(
                    b.init,
                    "const {show}=v=>{{if(v){{{n}.isConnected?$show({n}):setTimeout(()=>{{if({n}.isConnected)$show({n})}})}}else if({n}.open){n}.close()}};{n}.onclose=()=>{{const $in=false;{}}};{n}.onclick=e=>{{if(e.target==={n}){n}.close()}};{close}.onclick=()=>{n}.close();$sheet({n},{head});",
                    self.handler(write)
                );
                b.code(&Reads::of(read), &format!("{show}({x});"), &format!("{show}({x});"));
            }
            "tabs" => {
                let (read, write) = el.bind.as_ref().expect("checked");
                let label = &el.texts[0];
                b.open("div", &format!(" class=\"b-tabs\" role=\"tablist\"{}", self.attr("aria-label", label)));
                self.live_attr(b, "aria-label", label, false);
                // The arrow keys move between tabs, as they do in any app.
                let list = self.node(b, None);
                let _ = write!(
                    b.init,
                    "{list}.onkeydown=e=>{{const d=e.key===\"ArrowRight\"?1:e.key===\"ArrowLeft\"?-1:0;if(d){{const t=[...{list}.children],i=(t.indexOf(document.activeElement)+d+t.length)%t.length;t[i].focus();t[i].click()}}}};"
                );
                let (x, reads, set) = (self.js.look(read, self.names), Reads::of(read), self.handler(write));
                for option in &el.view {
                    let View::El(o) = option else { continue };
                    let Ek::Str(name) = &o.texts[0].kind else { continue };
                    b.open("button", " type=\"button\" role=\"tab\" class=\"b-tab\"");
                    let (n, q) = (self.node(b, None), quote(name));
                    self.text(b, &o.texts[0]);
                    b.close("button");
                    let mark = format!("{{const y={x}==={q};{n}.classList.toggle(\"b-on\",y);{n}.setAttribute(\"aria-selected\",y)}}");
                    b.code(&reads, &mark, &mark);
                    let _ = write!(b.init, "{n}.onclick=()=>{{const $in={q};{set}}};");
                }
                b.close("div");
            }
            "table" => {
                let class = self.class(el, "b-table");
                b.open("div", &class);
                self.extras(el, b);
                b.open("table", &format!(" style=\"--cols:{}\"", el.texts.len()));
                b.open("thead", "");
                b.open("tr", "");
                for heading in &el.texts {
                    b.open("th", " scope=\"col\"");
                    self.text(b, heading);
                    b.close("th");
                }
                b.close("tr");
                b.close("thead");
                b.open("tbody", "");
                self.views(&el.view, b);
                b.close("tbody");
                b.close("table");
                b.close("div");
            }
            "line" => {
                self.used.insert("table");
                b.open("tr", "");
                self.active(el, b);
                for cell in &el.texts {
                    b.open("td", "");
                    self.text(b, cell);
                    b.close("td");
                }
                if !el.view.is_empty() {
                    b.open("td", " class=\"b-cell-end\"");
                    self.views(&el.view, b);
                    b.close("td");
                }
                b.close("tr");
            }
            "skeleton" => {
                b.open("div", " class=\"b-skeleton\" role=\"status\" aria-label=\"Loading\"");
                for _ in 0..el.number.unwrap_or(3) {
                    b.open("div", "");
                    b.html.push_str("<i></i><i></i><i></i>");
                    b.close("div");
                }
                b.close("div");
            }
            "menu" => {
                for used in ["button", "icon"] {
                    self.used.insert(used);
                }
                let label = &el.texts[0];
                let round = el.styles.contains(&"round");
                b.open("span", " class=\"b-menu\"");
                let class = self.class(el, "b-btn");
                let class = if round { format!("{class}{}{}", self.attr("aria-label", label), self.attr("title", label)) } else { class };
                b.open("button", &format!(" type=\"button\"{class}"));
                let button = self.node(b, None);
                if let Some(icon) = el.icon {
                    self.svg(b, icon);
                }
                if round {
                    self.live_attr(b, "aria-label", label, false);
                    self.live_attr(b, "title", label, false);
                } else {
                    self.text(b, label);
                    self.svg(b, "chevron-down");
                }
                b.close("button");
                b.open("div", " class=\"b-pop\" popover");
                let list = self.node(b, None);
                self.views(&el.view, b);
                b.close("div");
                b.close("span");
                let _ = write!(b.init, "$menu({button},{list});");
            }
            "photo" => {
                self.used.insert("button");
                self.used.insert("toast");
                let (_, write) = el.bind.as_ref().expect("checked");
                let (label, round) = (&el.texts[0], el.styles.contains(&"round"));
                let class = self.class(el, "b-btn b-photo");
                let title = if round { self.attr("title", label) } else { String::new() };
                b.open("label", &format!("{class}{title}"));
                if round {
                    self.live_attr(b, "title", label, false);
                }
                self.svg(b, el.icon.unwrap_or("image"));
                if !round {
                    b.open("span", "");
                    self.text(b, label);
                    b.close("span");
                }
                b.open("input", &format!(" type=\"file\" accept=\"image/*\"{}", self.attr("aria-label", label)));
                self.live_attr(b, "aria-label", label, false);
                let n = self.node(b, None);
                let _ = write!(b.init, "$photo({n},$in=>{{{}}});", self.handler(write));
                self.disabled(el, b);
                b.close("");
                b.close("label");
            }
            "progress" => {
                let (label, at) = (&el.texts[0], el.at.as_ref().expect("checked"));
                b.open("div", " class=\"b-progress\"");
                b.open("div", "");
                b.open("span", "");
                self.text(b, label);
                b.close("span");
                if let Some(shown) = el.texts.get(1) {
                    b.open("b", "");
                    self.text(b, shown);
                    b.close("b");
                }
                b.close("div");
                b.open("div", &format!(" class=\"b-track\" role=\"progressbar\" aria-valuemin=\"0\" aria-valuemax=\"100\"{}", self.attr("aria-label", label)));
                self.live_attr(b, "aria-label", label, false);
                let track = self.node(b, None);
                b.open("div", "");
                let bar = self.node(b, None);
                b.close("div");
                b.close("div");
                b.close("div");
                // How much of the whole, from 0 to 100. Without of, at is a percentage.
                let mut reads = Reads::of(at);
                let x = self.js.look(at, self.names);
                let part = match &el.of {
                    Some(whole) => {
                        reads.add(whole);
                        format!("{x}/({}||1)*100", self.js.look(whole, self.names))
                    }
                    None => x,
                };
                let set = format!("{{const p=Math.max(0,Math.min(100,{part}));{bar}.style.width=p+\"%\";{track}.setAttribute(\"aria-valuenow\",Math.round(p))}}");
                b.code(&reads, &set, &set);
            }
            "chart" => {
                let title = &el.texts[0];
                let class = self.class(el, "b-chart");
                b.open("figure", &class);
                self.extras(el, b);
                let n = self.node(b, None);
                b.open("figcaption", "");
                self.text(b, title);
                b.close("figcaption");
                b.open("div", &format!(" class=\"b-c-box\" tabindex=\"0\" role=\"img\"{}", self.attr("aria-label", title)));
                self.live_attr(b, "aria-label", title, false);
                b.close("div");
                // The points are also a list, for people who cannot see the chart.
                b.open("ul", " class=\"b-c-list\"");
                let before = std::mem::take(&mut b.reads);
                self.views(&el.view, b);
                b.close("ul");
                b.close("figure");
                let inside = std::mem::replace(&mut b.reads, before);
                b.reads.extend(&inside);
                let draw = self.id("w");
                let _ = write!(b.init, "const {draw}=$chart({n},{});", el.styles.contains(&"trend"));
                let mut when = vec!["c".to_string()];
                when.extend(dirty(&inside));
                let _ = write!(b.update, "if({}){draw}();", when.join("||"));
            }
            "point" => {
                let at = el.at.as_ref().expect("checked");
                b.open("li", "");
                let n = self.node(b, None);
                self.follow(b, at, &|v| format!("{n}.dataset.v={v}"));
                b.open("span", "");
                self.text(b, &el.texts[0]);
                b.close("span");
                b.open("b", "");
                match el.texts.get(1) {
                    Some(shown) => self.text(b, shown),
                    None => {
                        let plain = Ex { ty: Type::Str, line: at.line, kind: Ek::Template(vec![Piece::Value(at.clone())]) };
                        self.text(b, &plain);
                    }
                }
                b.close("b");
                b.close("li");
            }
            "divider" => {
                b.open("hr", " class=\"b-divider\"");
                b.close("");
            }
            "select" => {
                let (read, write) = el.bind.as_ref().expect("checked");
                let label = &el.texts[0];
                b.open("select", &format!(" class=\"b-input b-select\"{}", self.attr("aria-label", label)));
                self.live_attr(b, "aria-label", label, false);
                let n = self.node(b, None);
                for option in &el.view {
                    if let View::El(o) = option {
                        b.open("option", "");
                        self.text(b, &o.texts[0]);
                        b.close("option");
                    }
                }
                let reads = Reads::of(read);
                let x = self.js.look(read, self.names);
                b.code(&reads, &format!("{n}.value={x};"), &format!("const x={x};if({n}.value!==x){n}.value=x;"));
                let _ = write!(b.init, "{n}.onchange=()=>{{const $in={n}.value;{}}};", self.handler(write));
                self.disabled(el, b);
                b.close("select");
            }
            "check" => {
                let (read, write) = el.bind.as_ref().expect("checked");
                b.open("label", " class=\"b-check\"");
                b.open("input", " type=\"checkbox\"");
                let n = self.node(b, None);
                let reads = Reads::of(read);
                let x = self.js.look(read, self.names);
                b.code(&reads, &format!("{n}.checked={x};"), &format!("{n}.checked={x};"));
                let _ = write!(b.init, "{n}.onchange=()=>{{const $in={n}.checked;{}}};", self.handler(write));
                self.disabled(el, b);
                b.close("");
                b.open("span", "");
                self.text(b, &el.texts[0]);
                b.close("span");
                b.close("label");
            }
            other => unreachable!("no builder for {}", other),
        }
    }
}

/// The first letters of the first two words, as on a contact picture.
fn initials(name: &str) -> String {
    name.split_whitespace().take(2).filter_map(|w| w.chars().next()).collect::<String>().to_uppercase()
}

/// The color a name always gets behind its initials, as a hue. The muddy
/// yellows are left out.
fn hue(name: &str) -> u32 {
    name.trim().encode_utf16().fold(7u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32) % 9973) * 137 % 280 + 130
}

/// Writes the code that checks data arriving from outside (storage or a
/// server) against its BOLD type, so nothing of the wrong shape gets in.
#[derive(Default)]
struct Revive {
    done: Vec<String>,
    code: String,
}

impl Revive {
    const BASE: &'static str = "const $bad=w=>{const e=new Error(w);e.p=\"\";throw e};\nconst $rI=v=>Number.isSafeInteger(v)?v:$bad(\"should be a whole number\");\nconst $rF=v=>typeof v===\"number\"?v:$bad(\"should be a number\");\nconst $rS=v=>typeof v===\"string\"?v:$bad(\"should be text\");\nconst $rB=v=>typeof v===\"boolean\"?v:$bad(\"should be true or false\");\nconst $rL=r=>v=>Array.isArray(v)?v.map((x,i)=>{try{return r(x)}catch(e){if(e.p!==undefined)e.p=\"[\"+i+\"]\"+e.p;throw e}}):$bad(\"should be a list\");\nconst $rO=v=>v!==null&&typeof v===\"object\"&&!Array.isArray(v)?v:$bad(\"should be an object\");\nconst $rK=(v,k,r)=>{try{return r(v[k])}catch(e){if(e.p!==undefined)e.p=\".\"+k+e.p;throw e}};\n";

    /// A JavaScript function that returns a clean copy of a value, or throws.
    fn of(&mut self, ty: &Type, p: &Program) -> String {
        match ty {
            Type::Int => "$rI".into(),
            Type::Float => "$rF".into(),
            Type::Bool => "$rB".into(),
            Type::List(t) => format!("$rL({})", self.of(t, p)),
            Type::Struct(name) => {
                let f = ident("$r_", name);
                if !self.done.contains(name) {
                    self.done.push(name.clone());
                    let def = p.structs.iter().find(|s| s.name == *name).expect("checked");
                    let fields: Vec<String> =
                        def.fields.iter().map(|(n, t)| format!("{}:$rK(v,{},{})", key(n), quote(n), self.of(t, p))).collect();
                    let _ = writeln!(self.code, "const {f}=v=>($rO(v),{{{}}});", fields.join(","));
                }
                f
            }
            Type::Str | Type::Unit | Type::Unknown => "$rS".into(),
        }
    }
}

/// The empty value of a type, shown until loaded data arrives.
fn zero_of(ty: &Type, p: &Program) -> String {
    match ty {
        Type::Str => "\"\"".into(),
        Type::Bool => "false".into(),
        Type::List(_) => "[]".into(),
        Type::Struct(name) => {
            let def = p.structs.iter().find(|s| s.name == *name).expect("checked");
            let fields: Vec<String> = def.fields.iter().map(|(n, t)| format!("{}:{}", key(n), zero_of(t, p))).collect();
            format!("({{{}}})", fields.join(","))
        }
        _ => "0".into(),
    }
}

fn handlers<'v>(views: &'v [View], out: &mut Vec<&'v St>) {
    for v in views {
        match v {
            View::El(e) => {
                out.extend(e.action.iter());
                out.extend(e.bind.iter().map(|b| &b.1));
                handlers(&e.view, out);
            }
            View::If(branches) => branches.iter().for_each(|b| handlers(&b.1, out)),
            View::Each { view, .. } => handlers(view, out),
        }
    }
}

/// The colors, corners and font of a theme, as CSS variables.
fn look(t: &Theme) -> String {
    let [bg, panel, text, dim, accent, accent2, on_accent] = &t.colors;
    // A button runs from this color to the accent, away from the color of its
    // text, so the text is never harder to read than on the accent itself.
    let btn = match [accent, accent2, on_accent].map(|c| super::color::parse(c)) {
        [Some(a), Some(b), Some(on)] if super::color::contrast(on, b) < super::color::contrast(on, a) => {
            let light = on.0 < 128;
            super::color::hex(super::color::mix(a, if light { (255, 255, 255) } else { (0, 0, 0) }, if light { 0.28 } else { 0.2 }))
        }
        _ => accent2.clone(),
    };
    // Scroll bars, pickers and other parts the browser draws follow along.
    let dark = super::color::parse(bg).is_none_or(|c| super::color::contrast(c, (255, 255, 255)) > super::color::contrast(c, (0, 0, 0)));
    // A chosen font goes in front of the system fonts, which stay as a fallback.
    let generic = ["serif", "sans-serif", "monospace", "cursive", "system-ui"];
    let font: String = t
        .font
        .iter()
        .flat_map(|f| f.split(','))
        .map(|f| f.trim())
        .filter(|f| !f.is_empty())
        .map(|f| if generic.contains(&f) { format!("{f},") } else { format!("\"{f}\",") })
        .collect();
    format!(
        "color-scheme:{};--bg:{bg};--panel:{panel};--text:{text};--dim:{dim};--accent:{accent};--accent2:{accent2};--on-accent:{on_accent};--btn:{btn};--r:{}px;--font:{font}-apple-system,BlinkMacSystemFont,\"SF Pro Display\",\"Segoe UI\",Inter,sans-serif",
        if dark { "dark" } else { "light" },
        t.radius
    )
}

/// For the router: how to recognise a page with values in its address, and
/// where those values go.
fn matcher(at: usize, address: &[Result<String, usize>], app: &App, cells: &[String]) -> Option<String> {
    if address.iter().all(|p| p.is_ok()) {
        return None;
    }
    let whole: String = address.iter().map(|p| p.clone().unwrap_or("\0".into())).collect();
    let parts: Vec<String> = whole.split('/').map(|s| if s == "\0" { "null".into() } else { quote(s) }).collect();
    let (mut read, mut set) = (String::new(), String::new());
    for (k, g) in address.iter().filter_map(|p| p.as_ref().err()).enumerate() {
        if app.cells[*g].ty == Type::Int {
            let _ = write!(read, "const x{k}=Number(a[{k}]);if(!/^-?\\d+$/.test(a[{k}])||!Number.isSafeInteger(x{k}))return 0;");
        } else {
            let _ = write!(read, "const x{k}=a[{k}];");
        }
        let _ = write!(set, "if(!$v{at}||{0}!==x{k}){{{0}=x{k};{1}}}", cells[*g], mark(*g));
    }
    Some(format!("[{at},[{}],a=>{{{read}{set}$v{at}=1;return 1}}]", parts.join(",")))
}

pub fn html(app: &App, program: &Program, options: &Options) -> String {
    let cells: Vec<String> = app
        .cells
        .iter()
        .map(|c| ident(if c.kind == CellKind::Derive { "d_" } else { "s_" }, &c.name))
        .collect();
    let mut steps = Vec::new();
    app.pages.iter().for_each(|p| handlers(&p.view, &mut steps));
    handlers(&app.shared, &mut steps);
    steps.extend(app.timers.iter().map(|t| &t.1));
    steps.extend(app.keys.iter().map(|k| &k.1));
    let derived = (0..cells.len()).filter(|i| app.cells[*i].kind == CellKind::Derive).collect();
    let js = Js::new(program, cells.clone(), derived, &steps);
    let names = js.names(&app.locals, &[]);
    let mut b = Builder {
        js: &js,
        names: &names,
        templates: String::new(),
        ids: Cell::new(0),
        used: BTreeSet::new(),
        icons: BTreeSet::new(),
        uses_each: false,
        gallery: false,
    };

    let mut pages_html = String::new();
    let mut pages_js = Vec::new();
    for (i, p) in app.pages.iter().enumerate() {
        let mut block = Block::new();
        b.views(&p.view, &mut block);
        if p.narrow {
            b.used.insert("narrow");
        }
        let id = format!("page-{}", slug(&p.name));
        let _ = writeln!(
            pages_html,
            "<main class=\"b-page{}\" data-route=\"{}\" data-title=\"{}\" id=\"{}\"{}>{}</main>",
            if p.narrow { " b-narrow" } else { "" },
            esc(&p.route),
            esc(&if i == 0 { app.name.clone() } else { format!("{} · {}", p.name, app.name) }),
            id,
            if i > 0 { " hidden" } else { "" },
            block.html
        );
        if !block.init.is_empty() {
            let find = b.find(&block.nodes);
            pages_js.push(format!(
                "(()=>{{const r=document.getElementById({}){find};{}return c=>{{{}}}}})()",
                quote(&id),
                block.init,
                block.update
            ));
        }
    }

    // What belongs to the whole app sits beside the pages and is never hidden.
    if !app.shared.is_empty() {
        let mut block = Block::new();
        b.views(&app.shared, &mut block);
        let _ = writeln!(pages_html, "<div id=\"b-shared\" style=\"display:contents\">{}</div>", block.html);
        if !block.init.is_empty() {
            let find = b.find(&block.nodes);
            pages_js.push(format!(
                "(()=>{{const r=document.getElementById(\"b-shared\"){find};{}return c=>{{{}}}}})()",
                block.init, block.update
            ));
        }
    }

    let look_cell = app.cells.iter().position(|c| c.name == "look" && app.light.is_some());
    if let Some(g) = look_cell {
        // The app's own choice of light or dark goes in front of the device's.
        pages_js.push(format!(
            "(()=>{{const h=document.documentElement,f=()=>{{{0}===\"Light\"||{0}===\"Dark\"?h.dataset.look={0}:delete h.dataset.look;for(const m of document.querySelectorAll(\"meta[name=theme-color]\"))m.content=h.dataset.look?getComputedStyle(h).getPropertyValue(\"--bg\"):m.dataset.is}};f();return()=>{{if($d{1}&{2})f()}}}})()",
            cells[g],
            g / 30,
            1u32 << (g % 30)
        ));
    }
    let mut run = String::new();
    for (every, st) in &app.timers {
        let _ = writeln!(run, "setInterval(()=>{{if(!document.hidden){{{}}}}},{every});", b.handler(st));
    }
    if !app.keys.is_empty() {
        let all: Vec<String> = app.keys.iter().map(|(k, st)| format!("{}:()=>{{{}}}", quote(k), b.handler(st))).collect();
        let _ = write!(run, "const $K={{{}}};\n{KEYS}", all.join(","));
    }
    let matchers: Vec<String> = app.pages.iter().enumerate().filter_map(|(i, p)| matcher(i, &p.address, app, &cells)).collect();
    let router = if app.pages.len() > 1 { ROUTE.replace("/*MATCH*/", &matchers.join(",")) } else { String::new() };
    // Trying an app out keeps nothing on the device.
    let keeps = app.installable && !options.trying;
    let live = !pages_js.is_empty() || !run.is_empty() || app.base.is_some() || app.installable;
    let can_install = app.cells.iter().position(|c| c.name == "canInstall" && app.installable);

    let mut script = String::new();
    if live {
        let derived_count = app.cells.iter().filter(|c| c.kind == CellKind::Derive).count();
        let words = app.cells.len().div_ceil(30).max(1);
        let mut body = String::new();
        let zero: Vec<String> = (0..words).map(|w| format!("$d{w}=0")).collect();
        let _ = writeln!(body, "let {};", zero.join(","));

        // Values, in order. Saved ones start from what the device kept, and
        // loads start empty and are filled when their request answers.
        let storage = format!("bold:{}:", slug(&app.name));
        let (mut revive, mut values) = (Revive::default(), String::new());
        let (mut derive, mut saves, mut synced) = (String::new(), String::new(), String::new());
        let (mut loads, mut refetch, mut start) = (String::new(), String::new(), String::new());
        // Headers for a server are worked out when a request is made, so they
        // always carry the newest state, such as a sign-in token.
        let mut server_reads = Reads::default();
        let mut headers = String::new();
        for server in &app.servers {
            let _ = write!(headers, "if($on(u,{})){{", quote(&server.address));
            for (name, value) in &server.headers {
                server_reads.add(value);
                // A header with nothing in it is left out.
                let _ = write!(headers, "{{const v={};if(v!==\"\")h[{}]=v}}", js.look(value, &names), quote(name));
            }
            headers.push('}');
        }
        let functions = js.functions();
        let sends = functions.contains("$send(");
        let account = app.cells.iter().position(|c| c.kind == CellKind::Account);
        // Nothing is asked for on behalf of a page before it is first opened.
        let gate = |c: &super::Cell, reads: &mut Reads| {
            if let Some(p) = c.page {
                reads.globals.extend(app.pages[p].address.iter().filter_map(|a| a.as_ref().err()));
            }
            c.page.map(|p| format!("$v{p}"))
        };
        for (i, (c, name)) in app.cells.iter().zip(&cells).enumerate() {
            let (m, bit) = (mark(i), format!("$d{}&{}", i / 30, 1u32 << (i % 30)));
            let mut reads = Reads::of(&c.value);
            let gate = if matches!(c.kind, CellKind::Load | CellKind::Shared) { gate(c, &mut reads) } else { None };
            if let Some(s) = &c.shared {
                s.only.iter().for_each(|(_, e)| reads.add(e));
                reads.globals.extend(account);
            }
            if c.kind == CellKind::Load {
                reads.globals.extend(&server_reads.globals);
            }
            let changed = reads.changed();
            match c.kind {
                CellKind::State | CellKind::Address => {
                    let _ = writeln!(values, "let {}={};", name, js.value(&c.value, &names));
                }
                CellKind::Account => {
                    let _ = writeln!(values, "let {name}=($ses=$stored(),$acct());const $mine=()=>{name},$me=v=>{{{name}=v;{m}}};");
                }
                CellKind::Shared => {
                    let s = c.shared.as_ref().expect("checked");
                    let only: Vec<String> = s.only.iter().map(|(f, e)| format!("{}:{}", key(f), js.look(e, &names))).collect();
                    let _ = writeln!(values, "let {name}={{loading:false,failed:false,error:\"\",value:[],total:0,more:false}};");
                    let _ = writeln!(
                        loads,
                        "const $h{i}=$share({{c:{},on:()=>{},w:()=>({{{}}}),mine:{},old:{},n:{},e:{},get:()=>{name},set:v=>{{{name}=v;{m}}}}});",
                        s.collection,
                        gate.unwrap_or("1".into()),
                        only.join(","),
                        s.mine,
                        s.oldest,
                        s.take,
                        s.every
                    );
                    let _ = write!(refetch, "if({})f|=$h{i}.go();", changed.expect("the account is always read"));
                    let _ = write!(start, "$h{i}.go();");
                }
                CellKind::Derive => {
                    let x = js.value(&c.value, &names);
                    let _ = writeln!(values, "let {name}={x};");
                    if let Some(changed) = changed {
                        let _ = write!(derive, "if({changed}){{const x={x};if(x!=={name}){{{name}=x;{m}}}}}");
                    }
                }
                CellKind::Saved => {
                    let (r, k) = (revive.of(&c.ty, program), quote(&format!("{storage}{}", c.name)));
                    let _ = writeln!(values, "let {name}=$load({k},{r},{});", js.value(&c.value, &names));
                    let _ = write!(saves, "if({bit})$save({k},{name});");
                    let _ = write!(synced, "case {k}:{name}={r}(JSON.parse(e.newValue));{}{m}break;", js.unshare(i));
                }
                CellKind::Load => {
                    let (r, empty) = (revive.of(&c.ty, program), zero_of(&c.ty, program));
                    let url = js.look(&c.value, &names);
                    let url = gate.map_or(url.clone(), |g| format!("({g}?{url}:\"\")"));
                    let _ = writeln!(values, "let {name}={{loading:true,failed:false,error:\"\",value:{empty}}};");
                    // An installable app starts with what came last time, unless
                    // the request says who is asking: that is not kept.
                    let (begin, keep, calm) = if keeps {
                        let k = quote(&format!("load {} ", c.name));
                        (
                            format!("const o=Object.keys(h).length?null:{k}+u,w=o&&$held.get(o);let had=0;if(w!==null)try{{{name}={{loading:false,failed:false,error:\"\",value:{r}(w)}};{m}had=f=1}}catch{{}}if(!had)"),
                            "if(o)$held.put(o,v);".to_string(),
                            "if(had&&e instanceof TypeError)return;".to_string(),
                        )
                    } else {
                        Default::default()
                    };
                    // Only the newest request may answer, and an empty address means there is nothing to load.
                    let _ = writeln!(
                        loads,
                        "const $q{i}=(()=>{{let n=0,was;return()=>{{const u={url},h=$hd(u),key=u+\"\\n\"+JSON.stringify(h);if(key===was)return 0;was=key;const k=++n;if(u===\"\"){{{name}={{loading:false,failed:false,error:\"\",value:{empty}}};{m}return 1}}let f=0;{begin}if(!{name}.loading){{{name}={{...{name},loading:true}};{m}f=1}}fetch(u,{{headers:h}}).then($ans).then(a=>a.json()).then({r}).then(v=>{{if(k===n){{{name}={{loading:false,failed:false,error:\"\",value:v}};{m}{keep}$F()}}}},e=>{{if(k===n){{{calm}{name}={{...{name},loading:false,failed:true,error:$why(e)}};{m}$F()}}}});return f}}}})();"
                    );
                    if let Some(changed) = changed {
                        let _ = write!(refetch, "if({changed})f|=$q{i}();");
                    }
                    let _ = write!(start, "$q{i}();");
                }
            }
        }
        // What each send expects back, checked like everything else that arrives.
        let mut answers = String::new();
        for (k, ty) in js.answers().iter().enumerate() {
            let _ = writeln!(answers, "const $rv{k}={};", revive.of(ty, program));
        }
        let net = sends || app.cells.iter().any(|c| c.kind == CellKind::Load);
        let collections: Vec<String> = app
            .collections
            .iter()
            .map(|c| {
                let ty = Type::Struct(c.item.clone());
                // A field added to the struct later is empty in older items. An
                // item of the wrong shape is left out, not shown broken.
                format!(
                    "{{n:{0},busy:0,r:r=>{{try{{return[{1}({{...{2},...r.data,id:r.id,owner:r.owner_id||\"\",created:Date.parse(r.created_at)||0,changed:Date.parse(r.updated_at)||0}})]}}catch(e){{console.warn(\"BOLD: left out an item of \"+{0}+\": \"+(e.p||\"\").slice(1)+\" \"+e.message);return[]}}}}}}",
                    quote(&c.name),
                    revive.of(&ty, program),
                    zero_of(&ty, program)
                )
            })
            .collect();
        for p in 0..app.pages.len() {
            if app.pages[p].address.iter().any(|a| a.is_err()) {
                let _ = writeln!(body, "let $v{p}=0;");
            }
        }
        if !revive.done.is_empty() || !saves.is_empty() || net {
            body.push_str(Revive::BASE);
            body.push_str(&revive.code);
            body.push_str(&answers);
        }
        if !saves.is_empty() {
            body.push_str("let $S=0;const $load=(k,r,d)=>{try{const t=localStorage.getItem(k);if(t!==null)return r(JSON.parse(t))}catch{}return d};const $save=(k,v)=>{try{localStorage.setItem(k,JSON.stringify(v))}catch{}};\n");
        }
        if net {
            if !app.servers.is_empty() {
                // Compared as addresses, not as text, so a look-alike address
                // on another site can never receive this server's headers.
                body.push_str("const $on=(u,p)=>{try{const a=new URL(u,location.href),b=new URL(p,location.href);return a.origin===b.origin&&(b.pathname===\"/\"||a.pathname===b.pathname||a.pathname.startsWith(b.pathname.replace(/\\/$/,\"\")+\"/\"))}catch{return false}};\n");
            }
            let _ = writeln!(body, "const $hd=u=>{{const h={{}};{headers}return h}};");
            // A refusal from the server, with its own explanation when it gives one.
            body.push_str("const $ans=async a=>{if(a.ok)return a;let t=\"\";try{const j=await a.json();t=[j.message,j.msg,j.error_description,j.error].find(x=>typeof x===\"string\")||\"\"}catch{}throw new Error(\"the server answered \"+a.status+(t?\": \"+t:\"\"))};\n");
            body.push_str("const $why=e=>e.p!==undefined?\"the data did not match: \"+(e.p.replace(/^\\./,\"\")||\"it\")+\" \"+e.message:e instanceof SyntaxError?\"the answer was not JSON\":e instanceof TypeError?\"could not reach the server\":e.message;\n");
        }
        let page_code = pages_js.join(",\n");
        let toasts = app.base.is_some() || app.installable || b.used.contains("photo") || [&functions, &page_code, &run].iter().any(|c| c.contains("$toast("));
        if toasts {
            b.used.insert("toast");
            body.push_str(TOAST);
        }
        let parts = [
            ("menu", MENU), ("photo", PHOTO), ("chart", CHART), ("audio", MINI), ("video", PLAY), ("audio", PLAY), ("gallery", GALLERY),
            ("search", FIND), ("dialog", SHEET), ("reveal", REVEAL), ("reached", REACHED),
        ];
        for (i, (uses, code)) in parts.iter().enumerate() {
            if b.used.contains(uses) && !parts[..i].iter().any(|p| p.1 == *code && b.used.contains(p.0)) {
                body.push_str(&lean(code));
            }
        }
        if keeps {
            let _ = writeln!(body, "const $H={};", quote(&format!("{storage}held:")));
            body.push_str(&lean(HELD));
        }
        if app.installable {
            if can_install.is_some() || [&functions, &page_code, &run].iter().any(|c| c.contains("$install(")) {
                body.push_str(INSTALL);
            }
        }
        if let Some(base) = &app.base {
            let _ = writeln!(body, "const $BU={},$BK={},$BS={};", quote(&base.address), quote(&base.key), quote(&format!("{storage}session")));
            let _ = writeln!(body, "const $C=[{}];", collections.join(","));
            let mut client = BASE.replace("/*ONE*/", if base.one.is_some() { ONE } else { "" });
            for (at, code) in KEPT {
                client = client.replace(at, if keeps { code } else { "" });
            }
            body.push_str(&lean(&client));
            if let Some((id, _)) = &base.one {
                let _ = writeln!(
                    body,
                    "const $O={{id:{},page:\"https://boldone.io/sso-consent\",token:\"https://fdyhcokgnymevgtixwuf.supabase.co/functions/v1/oauth-token\"}};",
                    quote(id)
                );
                body.push_str(ONE_START);
            }
        }
        body.push_str(&values);
        body.push_str(&functions);
        if b.uses_each {
            body.push_str(EACH);
        }
        let moves = !b.templates.is_empty() || app.base.is_some();
        if moves {
            // Motion: content that arrives after the first render eases in,
            // and a few rows that leave ease out before they are removed.
            // $L is off while a page is first built and while rows are made in
            // bulk, so only what a person just caused is animated. People who
            // ask their device for less motion get none.
            body.push_str("const $still=matchMedia(\"(prefers-reduced-motion:reduce)\");let $L=0;const $in=(f,l)=>{if($L)for(let n=f;;n=n.nextSibling){if(n.nodeType===1){n.classList.add(\"b-in\");n.addEventListener(\"animationend\",()=>n.classList.remove(\"b-in\"),{once:true})}if(n===l)break}};\n");
            body.push_str("const $t=h=>{const t=document.createElement(\"template\");t.innerHTML=h;return t.content};\n");
            body.push_str(&b.templates);
        }
        let any: Vec<String> = (0..words).map(|w| format!("$d{w}")).collect();
        // $D brings derived values up to date. $F does that, starts any load
        // whose address changed, updates the page, then saves what changed.
        let any = any.join("|");
        let first = if derived_count > 0 {
            let _ = writeln!(body, "const $D=()=>{{if(!({any}))return;{derive}}};");
            "$D();"
        } else {
            ""
        };
        let first = if refetch.is_empty() { first.to_string() } else { format!("for(;;){{{first}let f=0;{refetch}if(!f)break}}") };
        let saves = if saves.is_empty() { String::new() } else { format!("if(!$S){{{saves}}}") };
        let _ = writeln!(
            body,
            "const $F=()=>{{if(!({any}))return;try{{{first}for(const p of $P)p(0)}}finally{{{saves}{}{}}}}};",
            zero.join(";"),
            if moves { ";$L=1" } else { "" }
        );
        body.push_str(&loads);
        if sends {
            // The answer comes later: check it, run the action that was named, then update the page.
            body.push_str("const $send=(m,u,b,r,ok,no)=>{const h=$hd(u);if(b!==undefined)h[\"Content-Type\"]=\"application/json\";fetch(u,{method:m,headers:h,body:b===undefined?undefined:JSON.stringify(b)}).then($ans).then(a=>a.text()).then(t=>r?r(t===\"\"?null:JSON.parse(t)):0).then(v=>{if(ok)try{ok(v)}finally{$F()}},e=>{if(no)try{no($why(e))}finally{$F()}else console.error(\"BOLD: a send failed: \"+$why(e))})};\n");
        }
        let _ = writeln!(body, "const $P=[{page_code}];");
        // Opening the first page fills in the values from its address.
        body.push_str(&router);
        if router.is_empty() && [&functions, &page_code, &run].iter().any(|c| c.contains("$go.")) {
            body.push_str("const $go={back(){history.back()}};\n");
        }
        if moves {
            body.push_str("$L=1;\n");
        }
        if !start.is_empty() {
            let _ = writeln!(body, "{start}$F();");
        }
        body.push_str(&run);
        if app.base.is_some() {
            body.push_str("$begin();\n");
        }
        if let Some(g) = can_install.filter(|_| !options.trying) {
            let _ = writeln!(
                body,
                "const $can=v=>{{{}=v;{}$F()}};addEventListener(\"beforeinstallprompt\",e=>{{e.preventDefault();$ask=e;$can(true)}});addEventListener(\"appinstalled\",()=>$can(false));if($ios&&!navigator.standalone)$can(true);",
                cells[g],
                mark(g)
            );
        } else if body.contains("$can(") {
            body.push_str("const $can=()=>{};\n");
        }
        if keeps {
            body.push_str("if(\"serviceWorker\"in navigator&&/^https?:$/.test(location.protocol))addEventListener(\"load\",()=>navigator.serviceWorker.register(\"worker.js\").catch(()=>{}));\n");
        }
        if !synced.is_empty() {
            // Another tab of the same app saved something: follow it.
            let _ = writeln!(
                body,
                "addEventListener(\"storage\",e=>{{if(e.newValue===null)return;try{{switch(e.key){{{synced}default:return}}}}catch{{return}}$S=1;try{{$F()}}finally{{$S=0}}}});"
            );
        }
        // Flags come first so that state read while starting up can clear them.
        let flags = js.global_flags();
        let flags = if flags.is_empty() { String::new() } else { format!("let {};\n", flags.join(",")) };
        let mut prelude = js.prelude();
        if options.runs.len() > 1 && prelude.contains("[line ${l}]") {
            // An app split across files names the file and the line in it.
            let runs: Vec<String> = options.runs.iter().map(|(at, file, line)| format!("[{at},{},{line}]", quote(file))).collect();
            prelude = prelude.replace("[line ${l}]", "[${$where(l)}]");
            prelude.insert_str(0, &format!("const $where=l=>{{let r;for(const x of [{}])if(x[0]<=l)r=x;return r[1]+\", line \"+(r[2]+l-r[0])}};\n", runs.join(",")));
        }
        let _ = write!(script, "(()=>{{\n{}{}{}}})();\n", prelude, flags, body);
    }
    if !live && !router.is_empty() {
        let _ = write!(script, "(()=>{{const $F=()=>{{}};\n{router}}})();\n");
    }
    if app.pages.len() > 1 {
        b.used.insert("glow");
    }

    let nav = if app.pages.len() > 1 {
        let links: Vec<String> = app
            .pages
            .iter()
            .filter(|p| p.listed)
            .map(|p| {
                let icon = p.icon.map_or(String::new(), |i| {
                    b.icons.insert(i);
                    b.used.insert("icon");
                    format!("<svg class=\"{}\" aria-hidden=\"true\"><use href=\"#i-{i}\"/></svg>", icons::class(i))
                });
                format!("<a href=\"#{0}\" data-nav=\"{0}\">{icon}<span>{1}</span></a>", esc(&p.route), esc(&p.name))
            })
            .collect();
        format!("<nav class=\"b-nav\">{}</nav>", links.join(""))
    } else {
        String::new()
    };
    let about = app.about.clone().unwrap_or_else(|| format!("{}, built with BOLD by BOLD Studios.", app.name));
    let mut css = format!(":root{{{}}}", look(&app.theme));
    if let Some(light) = &app.light {
        let l = look(light);
        let _ = write!(css, "@media(prefers-color-scheme:light){{:root:not([data-look=\"Dark\"]){{{l}}}}}:root[data-look=\"Light\"]{{{l}}}");
    }
    css.push_str(include_str!("base.css").trim());
    for (kinds, rule) in STYLES {
        if kinds.iter().any(|k| b.used.contains(k)) {
            css.push_str(rule);
        }
    }
    if !b.templates.is_empty() {
        css.push_str(STYLES.iter().find(|s| s.0 == ["motion"]).expect("defined above").1);
    }
    // Each icon is drawn once, out of sight, and every use points at it.
    let sprite = if b.icons.is_empty() {
        String::new()
    } else {
        let symbols: String =
            b.icons.iter().map(|i| format!("<symbol id=\"i-{i}\" viewBox=\"0 0 24 24\">{}</symbol>", drawing(i))).collect();
        format!("<svg width=\"0\" height=\"0\" style=\"position:absolute\" aria-hidden=\"true\">{symbols}</svg>\n")
    };
    let body = if app.sidebar { "<body class=\"b-side\">" } else { "<body>" };
    if app.sidebar {
        css.push_str(STYLES.iter().find(|s| s.0 == ["side"]).expect("defined above").1);
    }
    let mut head = format!("<link rel=\"icon\" href=\"{}\">\n", install::favicon(app));
    let bar = |t: &Theme, when: &str| format!("<meta name=\"theme-color\" content=\"{0}\" data-is=\"{0}\"{when}>\n", t.colors[0]);
    if let Some(light) = &app.light {
        head.push_str(&bar(light, " media=\"(prefers-color-scheme:light)\""));
        head.push_str(&bar(&app.theme, " media=\"(prefers-color-scheme:dark)\""));
    } else {
        head.push_str(&bar(&app.theme, ""));
    }
    if keeps {
        let _ = write!(
            head,
            "<link rel=\"manifest\" href=\"app.webmanifest\">\n<link rel=\"apple-touch-icon\" href=\"icon-apple.png\">\n<meta name=\"mobile-web-app-capable\" content=\"yes\">\n<meta name=\"apple-mobile-web-app-title\" content=\"{}\">\n",
            esc(&install::short(&app.name))
        );
        css.push_str(".b-brand{padding-top:calc(20px + env(safe-area-inset-top))}");
    }
    let cover = if app.installable { ", viewport-fit=cover" } else { "" };
    let script = if script.is_empty() { String::new() } else { format!("<script>\n\"use strict\";\n{}</script>\n", script) };
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"UTF-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0{cover}\">\n<title>{name}</title>\n<meta name=\"description\" content=\"{about}\">\n<meta property=\"og:title\" content=\"{name}\">\n<meta property=\"og:description\" content=\"{about}\">\n<meta property=\"og:type\" content=\"website\">\n{head}<style>{css}</style>\n</head>\n{body}\n{sprite}<div class=\"b-brand\"><b>{brand}</b>{nav}</div>\n{pages_html}<footer class=\"b-footer\">Designed and Developed by <a href=\"https://BOLDStudios.io\">BOLD Studios</a>. Built with BOLD.</footer>\n{script}</body>\n</html>\n",
        name = esc(&app.name),
        about = esc(&about),
        brand = esc(&app.name.to_uppercase()),
    )
}

