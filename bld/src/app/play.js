const $T=s=>{s=Math.max(0,Math.floor(s||0));const h=Math.floor(s/3600),m=Math.floor(s/60)%60,p=n=>String(n).padStart(2,"0");return(h?h+":"+p(m):m)+":"+p(s%60)},$M=new Set();
// The player around a video or a song: r is the element, m what plays.
const $play=(r,m,auto)=>{
const v=m.tagName==="VIDEO",I=n=>`<svg class="b-icon" aria-hidden="true"><use href="#i-${n}"/></svg>`,B=(k,n,l)=>`<button type="button" data-b="${k}" aria-label="${l}">${I(n)}</button>`;
const bar=document.createElement("div"),say=document.createElement("p");bar.className="b-v-bar";say.className="b-v-say";say.setAttribute("role","status");
bar.innerHTML=B("play","play","Play")+`<span class="b-v-t">0:00</span><input type="range" min="0" max="1000" value="0" aria-label="Position"><span class="b-v-t"></span>`+(v?B("mute","volume","Mute")+(m.querySelector("track")?B("words","captions","Captions"):"")+B("full","expand","Full screen"):"");
r.append(bar,say);
const q=k=>bar.querySelector(`[data-b=${k}]`),[at,all]=bar.querySelectorAll(".b-v-t"),line=bar.querySelector("input"),pb=q("play"),name=()=>r.getAttribute("aria-label")||"";
let big,hide,held=0;
if(v){big=document.createElement("button");big.type="button";big.className="b-v-big";big.innerHTML=I("play");r.append(big);m.tabIndex=-1}
const put=(b,i,l)=>{if(b){const u=b.querySelector("use");if(u.getAttribute("href")!=="#i-"+i)u.setAttribute("href","#i-"+i);b.setAttribute("aria-label",l)}};
const len=()=>isFinite(m.duration)?m.duration:0;
const draw=()=>{const d=len(),on=!m.paused;r.classList.toggle("b-v-on",on);
put(pb,on?"pause":m.ended?"replay":"play",on?"Pause":"Play");put(big,m.ended?"replay":"play","Play "+name());put(q("mute"),m.muted||!m.volume?"volume-off":"volume",m.muted?"Turn sound on":"Mute");
at.textContent=$T(m.currentTime);all.textContent=d?$T(d):"";if(!held)line.value=d?m.currentTime/d*1000:0;
line.setAttribute("aria-valuetext",$T(m.currentTime)+(d?" of "+$T(d):""));
const b=m.buffered,e=b.length?b.end(b.length-1):0;r.style.setProperty("--p",line.value/10+"%");r.style.setProperty("--b",(d?e/d*100:0)+"%");if(!v)$mini(m,r)};
const wake=()=>{r.classList.remove("b-v-idle");clearTimeout(hide);if(v&&!m.paused)hide=setTimeout(()=>{if(!bar.querySelector(":focus-visible"))r.classList.add("b-v-idle")},2200)};
const go=()=>{if(m.paused){say.textContent="";m.play().catch(()=>{})}else m.pause()};
const skip=s=>{if(len())m.currentTime=Math.max(0,Math.min(len(),m.currentTime+s))};
const full=()=>{if(document.fullscreenElement)document.exitFullscreen();else if(r.requestFullscreen)r.requestFullscreen().catch(()=>{});else if(m.webkitEnterFullscreen)m.webkitEnterFullscreen()};
const words=()=>{const t=m.textTracks[0];if(t){const on=t.mode!=="showing";t.mode=on?"showing":"hidden";q("words").setAttribute("aria-pressed",on)}};
const mute=()=>{m.muted=!m.muted;if(!m.muted&&!m.volume)m.volume=1};
const press={play:go,mute,full,words};
r.addEventListener("click",e=>{const b=e.target.closest("button"),k=b&&b.dataset.b,idle=r.classList.contains("b-v-idle");wake();
if(k)press[k]();else if(b&&b===big)go();else if(e.target===m){if(auto&&m.muted&&!m.paused)m.muted=false;else if(!(idle&&e.pointerType==="touch"))go()}else return;e.stopPropagation()});
if(v)m.addEventListener("dblclick",full);
r.addEventListener("keydown",e=>{if(e.metaKey||e.ctrlKey||e.altKey)return;const k=e.key,vol=d=>()=>{m.volume=Math.max(0,Math.min(1,m.volume+d));if(d>0)m.muted=false};
const f=k==="ArrowRight"?()=>skip(5):k==="ArrowLeft"?()=>skip(-5):k==="k"||k===" "&&(e.target===line||e.target===m)?go:k==="m"?mute:v&&k==="f"?full:v&&k==="c"&&q("words")?words:v&&e.target!==line&&k==="ArrowUp"?vol(.1):v&&e.target!==line&&k==="ArrowDown"?vol(-.1):0;
if(f){e.preventDefault();e.stopPropagation();f();wake()}});
line.oninput=()=>{held=1;if(len())m.currentTime=line.value/1000*len();draw()};line.onchange=()=>{held=0};
r.addEventListener("pointermove",wake);r.addEventListener("focusin",wake);
m.addEventListener("play",()=>{for(const o of $M)if(!o.isConnected)$M.delete(o);else if(o!==m&&!m.muted&&!o.muted)o.pause();
if(!m.muted&&"mediaSession"in navigator){const s=navigator.mediaSession,a=r.dataset.art;s.metadata=new MediaMetadata({title:name(),artist:r.dataset.by||"",artwork:a?[{src:a}]:[]});for(const[k,f]of[["play",()=>m.play()],["pause",()=>m.pause()],["seekbackward",()=>skip(-10)],["seekforward",()=>skip(10)]])try{s.setActionHandler(k,f)}catch{}}
wake()});
m.addEventListener("volumechange",()=>{if(!m.muted&&!m.paused)for(const o of $M)if(o!==m&&!o.muted)o.pause()});
for(const e of["play","pause","ended","timeupdate","durationchange","loadedmetadata","progress","volumechange","seeked","emptied"])m.addEventListener(e,draw);
m.addEventListener("pause",()=>r.classList.remove("b-v-idle"));
for(const[e,on]of[["waiting",1],["playing",0],["canplay",0],["pause",0],["error",0]])m.addEventListener(e,()=>r.classList.toggle("b-v-wait",!!on));
m.addEventListener("error",()=>{say.textContent=`This ${v?"video":"sound"} could not be played.`});m.addEventListener("loadstart",()=>{say.textContent=""});
$M.add(m);
// How long it is, and its first picture, are fetched once it comes near.
if(!v||auto||!m.poster)new IntersectionObserver(([e],o)=>{if(e.isIntersecting){o.disconnect();if(m.preload==="none")m.preload="metadata"}},{rootMargin:"300px"}).observe(r);
if(v){const w=m.textTracks[0],t=m.querySelector("track");
// Captions kept on another site are fetched first: a page may only show its own.
if(t&&new URL(t.src,location.href).origin!==location.origin)fetch(t.src).then(a=>a.ok?a.blob():Promise.reject()).then(b=>{t.src=URL.createObjectURL(b)}).catch(()=>{});
if(w){w.mode="hidden";q("words").setAttribute("aria-pressed","false");
// Above the controls, unless the captions say where they go.
t.addEventListener("load",()=>{for(const c of w.cues||[])if(c.line==="auto")c.line=-3})}
const calm=matchMedia("(prefers-reduced-motion:reduce)");let off=0,left=0;
if(auto)m.muted=true;m.addEventListener("pause",()=>{off=!left});m.addEventListener("play",()=>{off=0});
// One that plays by itself does so while most of it is in view, unless the
// person paused it. Any video stops once it is out of sight.
new IntersectionObserver(([e])=>{if(auto&&e.intersectionRatio>=.55&&m.paused&&!off&&!calm.matches){left=0;m.play().catch(()=>{})}
else if(!e.isIntersecting&&!m.paused&&document.fullscreenElement!==r&&!document.pictureInPictureElement){left=1;m.pause();setTimeout(()=>{left=0})}},{threshold:[0,.55]}).observe(r)}
draw()};
