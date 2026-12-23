// Written by bld build. Keeps this app on the device, so that it opens without
// a connection, and replaces the kept copy as soon as there is a newer one.
const N="/*NAME*/",V=N+"/*VERSION*/",PICTURES=N+"pictures",OWN=["app.webmanifest","icon-192.png","icon-512.png","icon-full.png","icon-apple.png"];
const HOME=new URL("./",location).href,own=new Set(OWN.map(f=>new URL(f,HOME).href));
addEventListener("install",e=>{skipWaiting();e.waitUntil(caches.open(V).then(c=>c.addAll([HOME,...OWN].map(f=>new Request(f,{cache:"reload"})))))});
addEventListener("activate",e=>e.waitUntil((async()=>{for(const k of await caches.keys())if(k.startsWith(N)&&k!==V&&k!==PICTURES)await caches.delete(k);await clients.claim()})()));
// The newest page when there is a connection. The kept one when there is none,
// when the server is in trouble, or when it has not answered in 3 seconds.
const page=async r=>{const c=await caches.open(V),kept=await c.match(HOME);if(!kept)return fetch(r);
const fresh=fetch(r).then(a=>{if(a.status>=500)throw 0;if(a.ok&&!a.redirected&&(a.headers.get("Content-Type")||"").includes("text/html"))c.put(HOME,a.clone());return a});
fresh.catch(()=>{});
try{return await Promise.race([fresh,new Promise((_,no)=>setTimeout(no,3000))])}catch{return kept}};
// Pictures are kept as they are seen, the newest eighty. A kept one shows at
// once and is looked up again behind it, so that a changed picture arrives.
const picture=(r,e)=>{const go=(async()=>{const c=await caches.open(PICTURES),had=await c.match(r);
const keep=async a=>{try{await c.put(r,a);const all=await c.keys();for(const o of all.slice(0,Math.max(0,all.length-80)))await c.delete(o)}catch{}};
const fresh=fetch(r).then(a=>{if(a.ok||a.type==="opaque")e.waitUntil(keep(a.clone()));return a});
if(!had)return fresh;e.waitUntil(fresh.catch(()=>{}));return had})();e.waitUntil(go.catch(()=>{}));return go};
addEventListener("fetch",e=>{const r=e.request,u=r.url.split(/[?#]/)[0];if(r.method!=="GET")return;
if(r.mode==="navigate"){if(u===HOME||u===HOME+"index.html")e.respondWith(page(r))}
else if(own.has(u))e.respondWith(caches.open(V).then(c=>c.match(u)).then(a=>a||fetch(r)));
else if(r.destination==="image"&&/^https?:/.test(u))e.respondWith(picture(r,e))});
