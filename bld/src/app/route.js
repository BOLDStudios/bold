const $go=(()=>{
const P=[...document.querySelectorAll(".b-page")],N=document.querySelectorAll("[data-nav]"),M=[/*MATCH*/],Y={},still=matchMedia("(prefers-reduced-motion:reduce)");
let now=null,id=0,seq=0;
const dec=s=>{try{return decodeURIComponent(s)}catch{return s}};
const stamp=()=>{let k=0;try{k=history.state&&history.state.bold||0;if(!k){k=Math.max(seq,id)+1;history.replaceState({bold:k},"")}}catch{k=++seq}seq=Math.max(seq,k);return k};
try{history.scrollRestoration="manual"}catch{}
const find=()=>{const h=location.hash.slice(1).split("?")[0],s=h.split("/"),on=P.find(p=>p.dataset.route===dec(h));if(on)return on;
for(const[i,t,f]of M)if(t.length===s.length&&t.every((x,k)=>x===null?s[k]!=="":x===dec(s[k]))&&f(t.flatMap((x,k)=>x===null?[dec(s[k])]:[])))return P[i];
return P[0]};
const show=on=>{for(const p of P)p.hidden=p!==on;for(const a of N){const y=a.dataset.nav===on.dataset.route;a.classList.toggle("on",y);y?a.setAttribute("aria-current","page"):a.removeAttribute("aria-current")}document.title=on.dataset.title};
const wipe=()=>{for(const e of document.querySelectorAll("[data-as]"))e.style.viewTransitionName=""};
const name=p=>{wipe();const used=new Set();for(const e of p.querySelectorAll("[data-as]")){const r=e.getBoundingClientRect(),n="b-"+e.dataset.as.replace(/[^\w-]/g,"_");if(r.width&&r.bottom>0&&r.top<innerHeight&&!used.has(n)){used.add(n);e.style.viewTransitionName=n}}};
const go=first=>{const on=find(),was=id;if(!first)Y[was]=scrollY;id=stamp();
const swap=()=>{$F();show(on);if(!first){scrollTo(0,Y[id]||0);on.tabIndex=-1;on.focus({preventScroll:true})}};
if(first||!document.startViewTransition||still.matches||document.hidden)swap();
else{document.body.classList.add("b-vt");name(now);const t=document.startViewTransition(()=>{swap();name(on)});t.ready.catch(()=>{});t.finished.then(wipe,wipe)}
now=on};
addEventListener("hashchange",()=>go());go(1);
return{back(){if(id>1&&history.length>1)history.back();else location.hash=P[0].dataset.route}}})();
