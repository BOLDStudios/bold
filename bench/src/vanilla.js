import {make} from "./data.js";
const app=document.getElementById("app"),bar=document.createElement("div"),grid=document.createElement("div");bar.className="b-row";grid.className="b-grid";grid.style.gridTemplateColumns="repeat(1,1fr)";app.append(bar,grid);
const T=document.createElement("template");T.innerHTML='<div class="b-card"><h3> </h3><p> </p><button type="button" class="b-btn b-quiet">select</button><button type="button" class="b-btn b-quiet">remove</button></div>';const row0=T.content.firstChild;
let rows=[],sel=null;
const add=d=>{const e=row0.cloneNode(true),h=e.firstChild,p=h.nextSibling;h.firstChild.nodeValue=d.id;p.firstChild.nodeValue=d.label;e._r=d;d.e=e;d.t=p.firstChild;rows.push(d);grid.appendChild(e)};
grid.onclick=ev=>{const b=ev.target.closest("button");if(!b)return;const e=b.parentNode;if(b===e.lastChild){rows.splice(rows.indexOf(e._r),1);e.remove()}else{if(sel)sel.classList.remove("b-on");(sel=e).classList.add("b-on")}};
const clear=()=>{rows=[];sel=null;grid.textContent=""};
const B={create1k(){clear();make(1000).forEach(add)},create10k(){clear();make(10000).forEach(add)},append1k(){make(1000).forEach(add)},update(){for(let i=0;i<rows.length;i+=10){const r=rows[i];r.t.nodeValue=r.label+=" !!!"}},swap(){if(rows.length>998){const a=rows[1],b=rows[998],n=a.e.nextSibling;grid.insertBefore(a.e,b.e);grid.insertBefore(b.e,n);rows[1]=b;rows[998]=a}},clear};
for(const k in B){const b=document.createElement("button");b.type="button";b.className="b-btn";b.textContent=k;b.onclick=B[k];bar.append(b)}
