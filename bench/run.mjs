// Races them in Chrome. Every version makes the same DOM with the same CSS.
// node run.mjs [vanilla,bold,svelte,react,reactc] [samples]
const pw=await import(process.env.PLAYWRIGHT||"playwright").then(m=>m.default??m);import {writeFileSync,readFileSync} from "fs";
const FW=process.argv[2]?process.argv[2].split(","):["vanilla","bold","svelte","react","reactc"];const N=+(process.argv[3]||15),WARM=5;
const b=await pw.chromium.launch({executablePath:process.env.CHROME||undefined,args:['--js-flags=--expose-gc','--enable-precise-memory-info']});
const ops={
 "create 1,000 rows":[["clear"],"create1k",q=>q.n()===1000],
 "replace all 1,000":[["create1k"],"create1k",(q,s)=>q.n()===1000&&q.id(0)!==s],
 "edit every 10th row":[["create1k"],"update",q=>q.l(990).endsWith("!!!")],
 "select a row":[["create1k"],"@select",q=>q.on(5)],
 "swap two rows":[["create1k"],"swap",(q,s)=>q.id(998)===s+1+""||+q.id(998)===+s+1],
 "remove a row":[["create1k"],"@remove",q=>q.n()===999],
 "add 1,000 to 1,000":[["create1k"],"append1k",q=>q.n()===2000],
 "clear 1,000 rows":[["create1k"],"clear",q=>q.n()===0],
 "create 10,000 rows":[["clear"],"create10k",q=>q.n()===10000]};
const res={};
for(let round=0;round<3;round++)for(const fw of FW){// Motion is switched off for every entry, so no one's removals are deferred.
 const p=await b.newPage({viewport:{width:1000,height:800},reducedMotion:'reduce'});await p.route("https://bench.test/",r=>r.fulfill({status:200,contentType:"text/html",headers:{"Cross-Origin-Opener-Policy":"same-origin","Cross-Origin-Embedder-Policy":"require-corp"},body:readFileSync(`out/${fw}/index.html`,"utf8")}));await p.goto("https://bench.test/");if(!await p.evaluate(()=>crossOriginIsolated))throw new Error("coarse timer");
 for(const[name,[pre,act,ok]]of Object.entries(ops)){const n=name.includes("10,000")?6:N;
  const t=await p.evaluate(async([pre,act,ok,n,warm])=>{
   ok=eval(ok);const g=document.querySelector(".b-grid"),btn=t=>[...document.querySelectorAll(".b-row button")].find(x=>x.textContent===t);
   const card=i=>g.querySelectorAll(":scope>.b-card")[i];
   const q={n:()=>g.querySelectorAll(':scope>:not(.b-out)').length,id:i=>g.children[i].firstChild.textContent,l:i=>g.children[i].children[1].textContent,on:i=>g.children[i].classList.contains("b-on")};
   const settle=()=>new Promise(r=>requestAnimationFrame(()=>setTimeout(r)));
   const out=[];
   for(let k=0;k<n+warm;k++){for(const x of pre){btn("clear").click();await settle();btn(x).click();await settle()}
    const target=act==="@select"?card(5).children[2]:act==="@remove"?card(3).children[3]:btn(act);const s=q.n()?q.id(0):null;document.body.offsetHeight;gc();
    const t0=performance.now();target.click();let c=0;while(!ok(q,s)){if(++c>200)throw new Error("never finished "+act);await null}const t1=performance.now();document.body.offsetHeight;const t2=performance.now();
    if(k>=warm)out.push([t1-t0,t2-t0]);await settle()}
   return out},[pre,act,ok.toString(),n,WARM]);
  ((res[fw]??={})[name]??=[]).push(...t)}
 res[fw].heap??=await p.evaluate(async()=>{const x=t=>[...document.querySelectorAll(".b-row button")].find(b=>b.textContent===t).click();x("create1k");await new Promise(r=>setTimeout(r,300));gc();gc();return performance.memory.usedJSHeapSize/1048576});
 await p.close()}
await b.close();
const med=a=>{a=[...a].sort((x,y)=>x-y);return a[a.length>>1]};const T={};
for(const n of Object.keys(ops)){T[n]={};for(const f of FW)T[n][f]=[med(res[f][n].map(x=>x[0])),med(res[f][n].map(x=>x[1]))]}
console.log("script ms (then with layout)");for(const[n,r]of Object.entries(T))console.log(n.padEnd(22),FW.map(f=>`${f} ${r[f][0].toFixed(2)} (${r[f][1].toFixed(1)})`.padEnd(24)).join(""));
const geo=(f,i)=>Math.exp(Object.values(T).reduce((s,r)=>s+Math.log(Math.max(r[f][i],.01)/Math.max(r.vanilla?.[i]??1,.01)),0)/Object.keys(T).length);
console.log("geo mean vs vanilla: script",FW.map(f=>f+" "+geo(f,0).toFixed(2)).join("  "),"| total",FW.map(f=>f+" "+geo(f,1).toFixed(2)).join("  "));console.log("heap MB",FW.map(f=>f+" "+res[f].heap.toFixed(2)).join("  "));
writeFileSync("out/result.json",JSON.stringify({T,heap:Object.fromEntries(FW.map(f=>[f,res[f].heap]))},null,1));
