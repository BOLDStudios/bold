const $toast=(t,l,f)=>{
let B=document.getElementById("b-toasts");
if(!B){B=document.createElement("div");B.id="b-toasts";B.popover="manual";B.setAttribute("role","status");B.setAttribute("aria-live","polite");document.body.append(B)}
const n=document.createElement("div"),s=document.createElement("span");n.className="b-toast";s.textContent=t;n.append(s);
let T,over=false;
const out=()=>{if(over)return;over=true;clearTimeout(T);n.classList.add("b-gone");setTimeout(()=>{n.remove();if(!B.children.length&&B.matches(":popover-open"))B.hidePopover()},180)};
const wait=()=>{T=setTimeout(out,l?7000:4000)};
if(l){const b=document.createElement("button");b.type="button";b.textContent=l;b.onclick=()=>{out();f()};n.append(b)}
n.onpointerenter=()=>clearTimeout(T);n.onpointerleave=()=>{if(!over)wait()};n.$out=out;
const live=[...B.children].filter(c=>!c.classList.contains("b-gone"));if(live.length>2)live[0].$out();
B.append(n);try{if(B.matches(":popover-open"))B.hidePopover();B.showPopover()}catch{}
wait()};
