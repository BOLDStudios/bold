const $menu=(b,p)=>{
b.popoverTargetElement=p;b.setAttribute("aria-haspopup","menu");b.setAttribute("aria-expanded","false");
const shut=()=>{if(p.matches(":popover-open"))p.hidePopover()};
p.addEventListener("beforetoggle",e=>{const o=e.newState==="open";b.setAttribute("aria-expanded",o);if(o)p.style.opacity=0});
p.addEventListener("toggle",e=>{
if(e.newState!=="open"){removeEventListener("scroll",shut,true);return}
const r=b.getBoundingClientRect(),w=p.offsetWidth,h=p.offsetHeight,up=r.bottom+6+h>innerHeight&&r.top-6-h>0;
p.style.left=Math.max(8,Math.min(r.left>innerWidth/2?r.right-w:r.left,innerWidth-w-8))+"px";
p.style.top=(up?r.top-6-h:r.bottom+6)+"px";p.style.opacity="";
addEventListener("scroll",shut,{capture:true,passive:true});
const f=p.querySelector("button:enabled,a");if(f)f.focus()});
p.addEventListener("click",e=>{if(e.target.closest("button,a"))shut()});
p.addEventListener("keydown",e=>{const d=e.key==="ArrowDown"?1:e.key==="ArrowUp"?-1:0;if(!d)return;e.preventDefault();
const a=[...p.querySelectorAll("button:enabled,a")];if(a.length)a[(a.indexOf(document.activeElement)+d+a.length)%a.length].focus()})};
