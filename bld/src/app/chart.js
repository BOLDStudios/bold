const $chart=(n,trend)=>{
const [,box,list]=n.children,S="http://www.w3.org/2000/svg",still=matchMedia("(prefers-reduced-motion:reduce)");
const el=(c,p)=>{const e=document.createElement("div");e.className=c;(p||box).append(e);return e};
const grid=el("b-c-grid"),plot=el("b-c-plot"),marks=el("b-c-marks",plot),foot=el("b-c-foot"),tip=el("b-c-tip");
let P=[],hot=-1,W=0,first=1,X=[],Y=[],svg,line,area,dot,cross;
if(trend){svg=document.createElementNS(S,"svg");area=document.createElementNS(S,"path");line=document.createElementNS(S,"path");area.setAttribute("class","b-c-area");line.setAttribute("class","b-c-line");svg.append(area,line);marks.append(svg);cross=el("b-c-cross",plot);dot=el("b-c-dot",plot)}
const show=i=>{hot=i;const p=P[i];tip.hidden=!p;
if(trend){cross.hidden=!p;const j=p?i:P.length-1;dot.hidden=!P.length;if(P.length){dot.style.left=X[j]+"px";dot.style.top=Y[j]+"px"}if(p)cross.style.left=X[i]+"px"}
else[...marks.children].forEach((m,j)=>m.classList.toggle("b-c-hot",j===i));
if(!p)return;const b=document.createElement("b"),s=document.createElement("span");b.textContent=p.s;s.textContent=p.t;tip.replaceChildren(b,s);
const w=tip.offsetWidth,x=plot.offsetLeft+X[i];tip.style.left=Math.max(0,Math.min(x-w/2,box.clientWidth-w))+"px";tip.style.top=Math.max(-8,Y[i]-tip.offsetHeight-12)+"px"};
const draw=()=>{
P=[...list.children].filter(l=>!l.classList.contains("b-out")).map(l=>({t:l.children[0].textContent,s:l.children[1].textContent,v:+l.dataset.v||0}));
W=box.clientWidth;if(!W)return;
const H=box.clientHeight-28,V=P.map(p=>p.v);let hi=Math.max(0,...V),lo=Math.min(0,...V);if(hi===lo)hi=1;
let st=(hi-lo)/4;const m=10**Math.floor(Math.log10(st)),q=st/m;st=(q<=1?1:q<=2?2:q<=2.5?2.5:q<=5?5:10)*m;if(V.every(Number.isInteger))st=Math.max(1,Math.ceil(st));
hi=Math.ceil(hi/st-1e-9)*st;lo=Math.floor(lo/st+1e-9)*st;
const big=Math.max(hi,-lo)>=1e4,F=new Intl.NumberFormat(undefined,big?{notation:"compact",maximumFractionDigits:1}:{maximumFractionDigits:2});
const u=P.length&&P.every(p=>/^-?[$€£¥₦₹R]/.test(p.s))?P[0].s.replace("-","")[0]:"";
const T=[];for(let t=lo;t<=hi+st/2;t+=st)T.push(+t.toFixed(10));
const N=T.map(t=>(t<0?"-":"")+u+F.format(Math.abs(t))),L=Math.max(...N.map(t=>t.length))*7+12,R=8,pw=W-L-R,y=v=>8+(H-8)*(1-(v-lo)/(hi-lo));
grid.replaceChildren(...T.map((t,i)=>{const g=document.createElement("div"),s=document.createElement("span");g.style.top=y(t)+"px";g.style.setProperty("--l",L+"px");if(t===0)g.className="b-c-zero";s.textContent=N[i];g.append(s);return g}));
plot.style.left=L+"px";plot.style.width=pw+"px";plot.style.height=H+"px";
const k=P.length,band=pw/Math.max(1,k);
X=P.map((p,i)=>trend?(k<2?pw/2:4+i*(pw-8)/(k-1)):band*(i+.5));Y=P.map(p=>y(p.v));
if(trend){svg.setAttribute("width",pw);svg.setAttribute("height",H);const d=P.map((p,i)=>(i?"L":"M")+X[i].toFixed(1)+" "+Y[i].toFixed(1)).join("");
line.setAttribute("d",d||"M0 0");area.setAttribute("d",k?d+`L${X[k-1].toFixed(1)} ${y(0)}L${X[0].toFixed(1)} ${y(0)}Z`:"M0 0");
if(first&&k&&!still.matches){const l=line.getTotalLength();line.animate([{strokeDasharray:l+" "+l,strokeDashoffset:l},{strokeDasharray:l+" "+l,strokeDashoffset:0}],{duration:700,easing:"cubic-bezier(.3,.7,.2,1)"});area.animate([{opacity:0},{opacity:1}],700)}}
else{const w=Math.max(2,Math.min(24,band-2,band*.66)),z=y(0);while(marks.children.length>k)marks.lastChild.remove();
P.forEach((p,i)=>{let b=marks.children[i],fresh=!b;if(fresh){b=el("b-c-bar",marks);el("",b)}
b.style.left=band*i+"px";b.style.width=band+"px";const f=b.firstChild,h=Math.abs(Y[i]-z),set=()=>{f.style.height=Math.max(h,p.v?2:0)+"px";f.style.top=Math.min(Y[i],z)+"px"};
f.style.width=w+"px";f.className=p.v<0?"b-c-neg":"";if(fresh&&!still.matches){f.style.height="0px";f.style.top=z+"px";f.offsetHeight}set()})}
const every=Math.max(1,Math.ceil(Math.max(...P.map(p=>p.t.length),1)*6.6/Math.max(1,band-8)));
foot.style.left=L+"px";foot.style.width=pw+"px";
foot.replaceChildren(...P.flatMap((p,i)=>{if(i%every)return[];const s=document.createElement("span");s.textContent=p.t;s.style.left=X[i]+"px";if(trend&&every===1&&k>1&&(i===0||i===k-1))s.className=i?"b-c-r":"b-c-l";return[s]}));
if(k)first=0;show(hot<k?hot:-1)};
box.onpointermove=e=>{if(!P.length)return;const x=e.clientX-plot.getBoundingClientRect().left;let b=0;X.forEach((v,i)=>{if(Math.abs(v-x)<Math.abs(X[b]-x))b=i});show(b)};
box.onpointerleave=()=>show(-1);box.onblur=()=>show(-1);
box.onkeydown=e=>{const d=e.key==="ArrowRight"?1:e.key==="ArrowLeft"?-1:0;if(d&&P.length){e.preventDefault();show(Math.max(0,Math.min(P.length-1,hot<0?(d>0?0:P.length-1):hot+d)))}};
new ResizeObserver(()=>{if(box.clientWidth!==W)draw()}).observe(box);
return draw};
