const $each=(A,K,M,X)=>{
let R=[],J=null,G=null,Q=null,T=0;
const out=r=>{for(let n=r.a,z=r.z;n;){const x=n.nextSibling;n.remove();if(n===z)break;n=x}};
const del=r=>{G?G.push(r):out(r)};
const put=(r,b)=>{const p=A.parentNode;for(let n=r.a,z=r.z;;){const x=n.nextSibling;if(n.nodeType===1)n.classList.remove("b-in");p.insertBefore(n,b);if(n===z)break;n=x}};
const add=(v,i,b)=>{const r=M(v,i);r.v=v;r.i=i;if(K)r.k=K(v,i);A.parentNode.insertBefore(r.f,b);if(J)J.push(r);return r};
const up=(r,v,i,all,c)=>{if(r.v!==v||X&&r.i!==i){r.v=v;r.i=i;r.u(v,i,1)}else if(all)r.u(v,i,c)};
const wipe=q=>{if(R.length){const p=A.parentNode;if(q&&G&&R.length<13)R.forEach(del);else if(R[0].a===p.firstChild&&A===p.lastChild){p.textContent="";p.append(A)}else R.forEach(out)}R=[]};
const g=(L,all,c)=>{
const n=L.length,o=R.length;
if(!n)return wipe(1);
const N=new Array(n);
if(!o){for(let i=0;i<n;i++)N[i]=add(L[i],i,A);R=N;return}
let s=0,e=n-1,f=o-1;
if(!K){
for(;s<n;s++)if(s<o)up(N[s]=R[s],L[s],s,all,c);else N[s]=add(L[s],s,A);
for(;f>=n;f--)del(R[f]);
R=N;return}
while(s<=e&&s<=f&&R[s].k===K(L[s],s)){up(N[s]=R[s],L[s],s,all,c);s++}
while(e>=s&&f>=s&&R[f].k===K(L[e],e)){up(N[e]=R[f],L[e],e,all,c);e--;f--}
if(s>f){const b=e+1<n?N[e+1].a:A;for(;s<=e;s++)N[s]=add(L[s],s,b)}
else if(s>e)for(;s<=f;s++)del(R[s]);
else{
const m=new Map(),src=new Array(e-s+1).fill(-1),gone=[];
for(let i=s;i<=e;i++)m.set(K(L[i],i),i);
if(m.size<=e-s)console.warn("BOLD: two items in an each share the same by value");
let kept=0,last=-1,moved=false;
for(let j=s;j<=f;j++){const r=R[j],i=m.get(r.k);
if(i===undefined||src[i-s]>=0)gone.push(r);
else{kept++;src[i-s]=j;if(i<last)moved=true;else last=i;up(N[i]=r,L[i],i,all,c)}}
if(!kept&&s===0&&f===o-1)wipe(0);else gone.forEach(del);
const keep=moved?$lis(src):[];let t=keep.length-1;
for(let i=e;i>=s;i--){const b=i+1<n?N[i+1].a:A;
if(src[i-s]<0)N[i]=add(L[i],i,b);
else if(moved){if(t>=0&&keep[t]===i-s)t--;else put(N[i],b)}}}
R=N};
const f=(L,all,c)=>{if(Q){clearTimeout(T);Q.forEach(out);Q=null}const w=$L;$L=0;J=w?[]:null;G=w&&!$still.matches?[]:null;
let m=G&&K&&R.length&&R.length<61&&L.length<61?R:0;
if(m){let i=L.length;if(i===m.length){while(i--&&m[i].k===K(L[i],i));if(i<0)m=0}}
try{m?$glide(m,()=>g(L,all,c)):g(L,all,c)}finally{$L=w;if(J&&J.length<13)for(const r of J)$in(r.a,r.z);J=null;const q=G;G=null;if(q&&q.length){if(q.length<13){for(const r of q)for(let n=r.a;n;n=n.nextSibling){if(n.nodeType===1){n.classList.add("b-out");n.inert=true}if(n===r.z)break}Q=q;T=setTimeout(()=>{Q=null;R.length<61?$glide(R,()=>q.forEach(out)):q.forEach(out)},160)}else q.forEach(out)}}};
f.r=c=>{for(const r of R)r.u(r.v,r.i,c)};
return f};
const $lis=a=>{const p=a.slice(),r=[];for(let i=0;i<a.length;i++){if(a[i]<0)continue;let l=0,h=r.length;while(l<h){const m=l+h>>1;if(a[r[m]]<a[i])l=m+1;else h=m}if(l)p[i]=r[l-1];r[l]=i}let u=r.length,v=r[u-1];while(u-->0){r[u]=v;v=p[v]}return r};
const $glide=(R,fn)=>{const E=[];for(const r of R)for(let n=r.a;n;n=n.nextSibling){if(n.nodeType===1)E.push(n);if(n===r.z)break}
const W=E.map(n=>n.getBoundingClientRect());fn();
for(const n of E)if(n.$g){n.$g.cancel();n.$g=0}
const B=E.map(n=>n.isConnected&&n.getBoundingClientRect());
E.forEach((n,i)=>{const b=B[i],w=W[i];if(!b||!w.width)return;const x=w.left-b.left,y=w.top-b.top;if(x||y)n.$g=n.animate([{transform:`translate(${x}px,${y}px)`},{transform:"none"}],{duration:260,easing:"cubic-bezier(.2,.8,.2,1)"})})};
