// The keyboard starts in the first field. On a phone it stays away until the
// person asks for it by pressing one.
const $show=d=>{if(d.open)return;d.showModal();const q=matchMedia("(pointer:fine)").matches&&d.querySelector("input:not([type=file]),textarea,select");d.tabIndex=-1;(q||d).focus()};
// On a phone a dialog is a sheet at the bottom. Its top edge can be pulled
// down: past a third of the way, or with a flick, it closes.
const $sheet=(d,h)=>{let y=null,m=0,t=0;h.addEventListener("pointerdown",e=>{if(innerWidth>760||e.target.closest("button"))return;y=e.clientY;m=0;t=e.timeStamp;h.setPointerCapture(e.pointerId);d.style.transition="none"});
h.addEventListener("pointermove",e=>{if(y!==null){m=Math.max(0,e.clientY-y);d.style.transform=`translateY(${m}px)`}});
const up=e=>{if(y===null)return;y=null;d.style.transition=d.style.transform="";if(m>Math.min(90,d.offsetHeight*.35)||m>24&&m/(e.timeStamp-t)>.35)d.close()};h.addEventListener("pointerup",up);h.addEventListener("pointercancel",up)};
