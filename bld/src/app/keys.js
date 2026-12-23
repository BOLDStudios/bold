addEventListener("keydown",e=>{const t=e.target,m=e.metaKey||e.ctrlKey,n={" ":"space",ArrowLeft:"left",ArrowRight:"right",ArrowUp:"up",ArrowDown:"down"}[e.key]||e.key.toLowerCase(),k=(m?"mod+":"")+n;
if(e.isComposing||e.altKey||e.defaultPrevented||!m&&(document.querySelector("dialog[open],.b-pop:popover-open")||n!=="escape"&&t.closest&&t.closest("input,textarea,select,[contenteditable]")||(n==="space"||n==="enter")&&t.closest&&t.closest("button,a,[role=tab]")))return;
const f=$K[k];if(f){e.preventDefault();f()}});
