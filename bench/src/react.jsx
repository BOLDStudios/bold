import {memo,useState,useCallback} from "react";import {createRoot} from "react-dom/client";import {make} from "./data.js";
const Row=memo(({row,on,select,remove})=><div className={on?"b-card b-on":"b-card"}><h3>{row.id}</h3><p>{row.label}</p><button type="button" className="b-btn b-quiet" onClick={()=>select(row.id)}>select</button><button type="button" className="b-btn b-quiet" onClick={()=>remove(row.id)}>remove</button></div>);
const B=({t,f})=><button type="button" className="b-btn" onClick={f}>{t}</button>;
function App(){const[rows,setRows]=useState([]);const[sel,setSel]=useState(0);
const remove=useCallback(id=>setRows(r=>r.filter(x=>x.id!==id)),[]);
return <><div className="b-row"><B t="create1k" f={()=>{setRows(make(1000));setSel(0)}}/><B t="create10k" f={()=>{setRows(make(10000));setSel(0)}}/><B t="append1k" f={()=>setRows([...rows,...make(1000)])}/><B t="update" f={()=>setRows(rows.map((r,i)=>i%10===0?{...r,label:r.label+" !!!"}:r))}/><B t="swap" f={()=>{if(rows.length>998){const r=rows.slice();[r[1],r[998]]=[r[998],r[1]];setRows(r)}}}/><B t="clear" f={()=>setRows([])}/></div>
<div className="b-grid" style={{gridTemplateColumns:"repeat(1,1fr)"}}>{rows.map(r=><Row key={r.id} row={r} on={r.id===sel} select={setSel} remove={remove}/>)}</div></>}
createRoot(document.getElementById("app")).render(<App/>);
