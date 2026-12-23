const $gallery=(()=>{let d,img,cap,count,set=[],at=0;
const calm=matchMedia("(prefers-reduced-motion:reduce)"),I=n=>`<svg class="b-icon" aria-hidden="true"><use href="#i-${n}"/></svg>`;
const show=i=>{at=(i+set.length)%set.length;const t=set[at];img.src=t.currentSrc||t.src;img.alt=t.alt;cap.textContent=t.alt;count.textContent=set.length>1?at+1+" of "+set.length:""};
// The picture grows from its place in the page to fill the screen, and back.
const morph=(a,b,f)=>{const h=document.documentElement;if(!document.startViewTransition||calm.matches||!a||document.hidden){f();return}
h.classList.add("b-morph");a.style.viewTransitionName="b-light";let n;const t=document.startViewTransition(()=>{a.style.viewTransitionName="";f();n=b();if(n)n.style.viewTransitionName="b-light"});
const done=()=>{if(n)n.style.viewTransitionName="";h.classList.remove("b-morph")};t.ready.catch(()=>{});t.finished.then(done,done)};
const here=t=>t&&t.isConnected&&t.getClientRects().length?t:null;
const shut=()=>{const t=here(set[at]);morph(t?img:null,()=>t,()=>d.close())};
const make=()=>{d=document.createElement("dialog");d.className="b-light";d.setAttribute("aria-label","Pictures");
d.innerHTML=`<img alt=""><button type="button" data-g="x" aria-label="Close">${I("x")}</button><button type="button" data-g="-1" aria-label="Picture before">${I("arrow-left")}</button><button type="button" data-g="1" aria-label="Next picture">${I("arrow-right")}</button><p><span></span><b></b></p>`;
document.body.append(d);img=d.querySelector("img");cap=d.querySelector("p span");count=d.querySelector("p b");img.draggable=false;
d.addEventListener("click",e=>{const b=e.target.closest("button");if(b)b.dataset.g==="x"?shut():show(at+ +b.dataset.g);else if(e.target===d||e.target.tagName==="P")shut()});
d.addEventListener("keydown",e=>{const s=e.key==="ArrowRight"?1:e.key==="ArrowLeft"?-1:0;if(s){e.preventDefault();show(at+s)}});
d.addEventListener("cancel",e=>{e.preventDefault();shut()});
d.addEventListener("close",()=>{const t=here(set[at]);if(t)t.closest("button").focus({preventScroll:true})});
let x=null,y=0;d.addEventListener("pointerdown",e=>{x=e.target.closest("button")?null:e.clientX;y=e.clientY});
d.addEventListener("pointerup",e=>{if(x===null)return;const w=e.clientX-x,h=e.clientY-y;x=null;if(Math.abs(w)>50&&Math.abs(w)>Math.abs(h))show(at-Math.sign(w));else if(h>90)shut()})};
return(n,max)=>{const lay=()=>{const B=[...n.querySelectorAll("button")],s=max?Math.min(max,B.length):B.length;B.forEach((b,i)=>{b.hidden=i>=s;if(i===s-1&&B.length>s)b.dataset.more="+"+(B.length-s);else delete b.dataset.more});n.dataset.n=s;n.dataset.k=s%3};
lay();new MutationObserver(lay).observe(n,{childList:true});
n.addEventListener("click",e=>{const t=e.target.closest("button");if(!t)return;if(!d)make();set=[...n.querySelectorAll("img")];d.classList.toggle("b-one",set.length<2);
const i=set.indexOf(t.querySelector("img"));morph(set[i],()=>img,()=>{show(i);d.showModal()})})}})();
