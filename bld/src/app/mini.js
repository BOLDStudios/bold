// A song keeps playing while the person looks around. Once its card is out of
// sight, a small bar takes over.
const $mini=(()=>{let B,m,r,T,u,o,out=0;const I=n=>`<svg class="b-icon" aria-hidden="true"><use href="#i-${n}"/></svg>`;
const draw=()=>{if(!m)return;if(!m.isConnected){m=null;B.hidden=true;return}B.hidden=!out;const on=!m.paused;u.setAttribute("href",on?"#i-pause":"#i-play");u.closest("button").setAttribute("aria-label",on?"Pause":"Play");T.textContent=r.getAttribute("aria-label");B.style.setProperty("--p",r.style.getPropertyValue("--p"))};
return(n,card)=>{if(m===n){draw();return}if(n.paused)return;
if(!B){B=document.createElement("div");B.className="b-mini";B.hidden=true;B.setAttribute("role","group");B.setAttribute("aria-label","Now playing");B.innerHTML=`<button type="button">${I("play")}</button><span></span><button type="button" aria-label="Stop">${I("x")}</button>`;document.body.append(B);
const[a,x]=B.querySelectorAll("button");T=B.querySelector("span");u=a.querySelector("use");a.onclick=()=>{m.paused?m.play().catch(()=>{}):m.pause()};x.onclick=()=>{m.pause();m=null;B.hidden=true};
o=new IntersectionObserver(([e])=>{out=!e.isIntersecting;draw()})}
o.disconnect();m=n;r=card;out=0;o.observe(card);draw()}})();
