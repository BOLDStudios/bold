const $plain=s=>s.normalize("NFD").replace(/[\u0300-\u036f]/g,"").toLowerCase().replace(/[^\p{L}\p{N}]+/gu," ").trim();
const $search=(b,d,q,l,none)=>{let on=[],at=0,id=0;const mac=/Mac|iP/.test(navigator.platform);
for(const k of b.querySelectorAll("kbd"))k.textContent=mac?"⌘K":"Ctrl K";
if(b.closest("#b-shared")){const h=document.querySelector(".b-brand");h.insertBefore(b,h.querySelector(".b-nav"))}
const mark=()=>{on.forEach((e,i)=>{const y=i===at;e.classList.toggle("b-on",y);e.setAttribute("aria-selected",y)});const e=on[at];if(e){q.setAttribute("aria-activedescendant",e.id);e.scrollIntoView({block:"nearest"})}else q.removeAttribute("aria-activedescendant")};
const sift=()=>{const w=$plain(q.value).split(" ").filter(Boolean),r=[];
for(const e of l.querySelectorAll(".b-result")){e.id=e.id||"b-r"+ ++id;const t=$plain([...e.querySelectorAll("b,small")].map(x=>x.textContent).join(" "));let s=0;
for(const x of w){const i=t.indexOf(x);if(i<0){s=-1;break}s+=i===0?3:t.includes(" "+x)?2:1}
e.hidden=true;if(s>=0)r.push([s,r.length,e])}
r.sort((a,c)=>c[0]-a[0]||a[1]-c[1]);on=r.slice(0,40).map((x,i)=>{x[2].hidden=false;x[2].style.order=i;return x[2]});at=0;none.hidden=on.length>0;mark()};
const open=()=>{if(d.open)return;q.value="";sift();d.showModal();q.focus()};
b.onclick=open;q.oninput=sift;
new MutationObserver(()=>{if(d.open){const was=on[at];sift();const i=on.indexOf(was);if(i>0){at=i;mark()}}}).observe(l,{childList:true,subtree:true,characterData:true});
d.addEventListener("click",e=>{if(e.target===d||e.target.closest(".b-result,.b-q button"))d.close()});
l.addEventListener("pointermove",e=>{const i=on.indexOf(e.target.closest(".b-result"));if(i>=0&&i!==at){at=i;mark()}});
q.addEventListener("keydown",e=>{const s=e.key==="ArrowDown"?1:e.key==="ArrowUp"?-1:0;if(s&&on.length){e.preventDefault();at=(at+s+on.length)%on.length;mark()}
else if(e.key==="Escape"){e.preventDefault();d.close()}
else if(e.key==="Enter"&&!e.isComposing){e.preventDefault();if(on[at])on[at].click()}});
addEventListener("keydown",e=>{if(e.key.toLowerCase()==="k"&&(mac?e.metaKey:e.ctrlKey)&&!e.shiftKey&&!e.altKey&&!e.defaultPrevented&&b.getClientRects().length){e.preventDefault();d.open?d.close():document.querySelector("dialog[open]")||open()}})};
