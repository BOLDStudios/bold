// What was last seen is kept on the device, so an app opens with it at once
// and still shows it when there is no connection.
const $held={get(k){try{return JSON.parse(localStorage.getItem($H+k))}catch{return null}},
put(k,v){try{const t=JSON.stringify(v);let l=$held.get("list")||[];l=[k,...l.filter(x=>x!==k)];if(t.length>3e5)return;for(const o of l.splice(24))localStorage.removeItem($H+o);localStorage.setItem($H+"list",JSON.stringify(l));localStorage.setItem($H+k,t)}catch{}},
clear(){try{for(const k of Object.keys(localStorage))if(k.startsWith($H))localStorage.removeItem(k)}catch{}}};
addEventListener("offline",()=>$toast("You're offline. This is what was here last."));addEventListener("online",()=>$toast("Back online."));
if(!navigator.onLine)setTimeout(()=>$toast("You're offline. This is what was here last."),600);
