<script module>class R{label=$state();constructor(r){this.id=r.id;this.label=r.label}}</script>
<script>
import {make} from "./data.js";
let rows=$state.raw([]),sel=$state.raw(0);
const mk=n=>make(n,r=>new R(r));
</script>
<div class="b-row"><button type="button" class="b-btn" onclick={()=>{rows=mk(1000);sel=0}}>create1k</button><button type="button" class="b-btn" onclick={()=>{rows=mk(10000);sel=0}}>create10k</button><button type="button" class="b-btn" onclick={()=>rows=[...rows,...mk(1000)]}>append1k</button><button type="button" class="b-btn" onclick={()=>{for(let i=0;i<rows.length;i+=10)rows[i].label+=" !!!"}}>update</button><button type="button" class="b-btn" onclick={()=>{if(rows.length>998){const r=rows.slice();[r[1],r[998]]=[r[998],r[1]];rows=r}}}>swap</button><button type="button" class="b-btn" onclick={()=>rows=[]}>clear</button></div>
<div class="b-grid" style="grid-template-columns:repeat(1,1fr)">{#each rows as r (r.id)}<div class={sel===r.id?"b-card b-on":"b-card"}><h3>{r.id}</h3><p>{r.label}</p><button type="button" class="b-btn b-quiet" onclick={()=>sel=r.id}>select</button><button type="button" class="b-btn b-quiet" onclick={()=>rows=rows.filter(x=>x!==r)}>remove</button></div>{/each}</div>
