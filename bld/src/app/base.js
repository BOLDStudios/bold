let $ses=null,$fresh=null,$n=0,$need=null;const $V=[],$ids=new Map();
const $say=e=>e instanceof TypeError?"could not reach the server":e.message;
const $raw=async(op,args,token)=>{const r=await fetch($BU,{method:"POST",headers:{"Content-Type":"application/json","x-bold-key":$BK,...(token?{Authorization:"Bearer "+token}:{})},body:JSON.stringify({op,args})});
let b=null;try{b=await r.json()}catch{}
if(!b||b.error){const e=new Error(b?b.error.message:"the server answered "+r.status);e.code=b?b.error.code:"";throw e}return b};
const $acct=x=>{const u=$ses&&$ses.u;return{signedIn:!!u,busy:false,confirmed:!!(u&&u.email_confirmed),id:u?u.id:"",name:u&&u.display_name||"",email:u&&u.email||"",photo:u&&u.avatar_url||"",error:"",notice:"",needsCode:false,newPassword:false,...x}};
const $who=x=>$me($acct(x));
const $stored=()=>{try{const s=JSON.parse(localStorage.getItem($BS));return s&&typeof s.a==="string"&&typeof s.r==="string"&&s.u&&typeof s.u.id==="string"?s:null}catch{return null}};
const $keep=s=>{$ses=s;/*FORGET*/try{s?localStorage.setItem($BS,JSON.stringify(s)):localStorage.removeItem($BS)}catch{}};
const $took=b=>({a:b.session.access_token,r:b.session.refresh_token,x:Date.parse(b.session.expires_at),u:b.user});
// Refresh tokens work once, and using one twice ends every session. So one tab
// refreshes at a time, and the others pick up what it stored.
const $renew=()=>$fresh||=(async()=>{const f=async()=>{const s=$stored();if(s&&$ses&&s.a!==$ses.a&&s.x-6e4>Date.now()){$ses=s;return}
const old=s||$ses;if(!old)return;try{$keep($took(await $raw("auth.refresh",{refresh_token:old.r})))}catch(e){if(e.code==="invalid_token"||e.code==="disabled"){$keep(null);$who({notice:"Your session ended. Sign in again."});$F()}else throw e}};
try{navigator.locks&&origin!=="null"?await navigator.locks.request($BS,f):await f()}finally{$fresh=null}})();
const $call=async(op,args)=>{if($ses&&$ses.x-6e4<Date.now())await $renew();const t=$ses&&$ses.a;
try{return await $raw(op,args,t)}catch(e){if(t&&(e.code==="unauthenticated"||e.code==="invalid_token")){if($ses&&$ses.a===t)await $renew();if($ses)return $raw(op,args,$ses.a)}throw e}};
const $act=async f=>{$me({...$mine(),busy:true,error:"",notice:""});$F();try{await f()}catch(e){$me({...$mine(),busy:false,error:$say(e)})}$F()};
const $in2=b=>{if(b.session){$keep($took(b));$need=null;$who()}
else if(b.confirmation_required)$who({notice:"Almost there. Open the link we sent to "+b.user.email+" to finish."});
else if(b.two_step_required||b.mfa_required){$need={op:b.two_step_required?"auth.two_step_verify":"auth.mfa.verify",ticket:b.ticket};$who({needsCode:true,notice:b.two_step_required?"We emailed a code to "+b.email_hint+".":"Enter the code from your authenticator app."})}
else throw new Error("this account needs a sign-in step that this app does not offer")};
const $here=()=>location.origin+location.pathname;
const $account={
in:(email,password)=>$act(async()=>$in2(await $raw("auth.signin",{email,password}))),
up:(name,email,password)=>$act(async()=>$in2(await $raw("auth.signup",{email,password,display_name:name,redirect_to:$here()}))),
out:()=>$act(async()=>{const t=$ses&&$ses.a;$keep(null);$who();$F();if(t)await $raw("auth.signout",{},t).catch(()=>{})}),
reset:email=>$act(async()=>{await $raw("auth.reset_request",{email,redirect_to:$here()});$who({notice:"If "+email+" has an account, a link to choose a new password is on its way."})}),
code:code=>$act(async()=>{if(!$need)throw new Error("sign in first");$in2(await $raw($need.op,{ticket:$need.ticket,code}))}),
fresh:word=>$act(async()=>{if(!$need||!$need.token)throw new Error("open the link from your email first");$in2(await $raw("auth.reset_confirm",{token:$need.token,new_password:word}))}),
change:(was,word)=>$act(async()=>{await $call("auth.password",{current_password:was,new_password:word});$who({notice:"Your password is changed."})}),
rename:name=>$act(async()=>{const b=await $call("auth.update",{display_name:name});$keep({...$ses,u:b.user});$who()})};
const $eq1=(w,x)=>Object.keys(w).every(k=>x[k]===w[k]);
// One `shared` line: what it asks for, what it shows, and when it asks again.
const $share=o=>{let n=0,was,seen="",want=o.n,wait=0;const C=$C[o.c];
const none={loading:false,failed:false,error:"",value:[],total:0,more:false};
const key=()=>o.on()?JSON.stringify([o.w(),$ses?$ses.u.id:""]):"";
const load=async quiet=>{const q=++n;try{let R=[],t=0,b;do{b=await $call("data.list",{collection:C.n,where:o.w(),order:o.old?"created_at.asc":"created_at.desc",limit:Math.min(200,want-R.length),offset:R.length,mine:o.mine});R=R.concat(b.records);t=b.total}while(b.records.length&&R.length<want&&R.length<t);
if(q!==n||C.busy)return;const s=JSON.stringify([R,t]);if(s===seen&&!o.get().failed&&!o.get().loading)return;seen=s;/*KEEP*/
const V=R.flatMap(C.r),had=new Map(o.get().value.map(x=>[JSON.stringify(x),x]));
o.set({...none,value:V.map(x=>had.get(JSON.stringify(x))||x),total:t,more:R.length<t})}
catch(e){if(q!==n||quiet&&e instanceof TypeError)return;seen="";o.set({...o.get(),loading:false,failed:true,error:$say(e)})}$F()};
const v={c:o.c,
go(){const k=key();if(k===was)return 0;was=k;n++;seen="";want=o.n;/*HELD*/o.set(k?{...none,loading:true}:none);if(k)load();return 1},
again(){if(was&&!document.hidden&&!C.busy)load(1)},
more(){if(was&&!wait&&o.get().more){wait=1;want+=o.n;load(1).finally(()=>{wait=0})}},
set(value,d){const g=o.get();o.set({...g,value,total:Math.max(0,g.total+(d||0))})},
apply(kind,x,id){const L=o.get().value,i=L.findIndex(y=>y.id===id);
if(kind==="add"){if(!was||!$eq1(o.w(),x)||o.mine&&!$ses)return;v.set(o.old?[...L,x]:[x,...L],1);return()=>{const l=o.get().value;v.set(l.filter(y=>y!==x),-1)}}
if(i<0)return;const old=L[i];
if(kind==="change"){v.set($eq1(o.w(),x)?L.map(y=>y.id===id?x:y):L.filter(y=>y.id!==id));return()=>{const l=o.get().value;v.set(l.some(y=>y.id===id)?l.map(y=>y.id===id?old:y):[...l.slice(0,i),old,...l.slice(i)])}}
v.set(L.filter(y=>y.id!==id),-1);return()=>{const l=o.get().value;v.set([...l.slice(0,i),old,...l.slice(i)],1)}},
swap(x,y){const L=o.get().value;if(L.includes(x))v.set(L.map(z=>z===x?y:z))}};
setInterval(()=>v.again(),o.e);$V.push(v);return v};
addEventListener("visibilitychange",()=>{if(!document.hidden)for(const v of $V)v.again()});/*AGAIN*/
// A write shows at once, and is taken back if the server refuses it.
const $write=(c,kind,item,ok,no)=>{const C=$C[c],views=$V.filter(v=>v.c===c),mine=["id","owner","created","changed"];
let id=typeof item==="string"?item:item.id,temp;
if(kind==="add"){temp="new-"+ ++$n;item={...item};const now=Date.now();for(const[k,x]of[["id",temp],["owner",$ses?$ses.u.id:""],["created",now],["changed",now]])if(k in item)item[k]=x;id=temp}
const undo=views.map(v=>v.apply(kind,item,id)).filter(Boolean);C.busy++;
const data=()=>Object.fromEntries(Object.entries(item).filter(([k])=>!mine.includes(k)));
const run=(async()=>{if(kind==="add")return(await $call("data.insert",{collection:C.n,data:data()})).record;
const i=$ids.has(id)?await $ids.get(id):id;
if(kind==="change")return(await $call("data.update",{collection:C.n,id:i,data:data()})).record;
await $call("data.delete",{collection:C.n,id:i});return null})();
if(temp){const p=run.then(r=>r.id);p.catch(()=>{});$ids.set(temp,p)}
run.then(r=>{const x=r&&C.r(r)[0];if(x)for(const v of views)v.swap(item,x);return x}).then(x=>{C.busy--;$L=0;$F();$L=1;if(ok)try{ok(x)}finally{$F()}},
e=>{C.busy--;undo.reverse().forEach(f=>f());if(no)no($say(e));else $toast("Not saved: "+$say(e));$F()}).finally(()=>{if(!C.busy)for(const v of views)v.again()})};
addEventListener("storage",e=>{if(e.key!==$BS)return;const s=$stored();if((s&&s.u.id)===($ses&&$ses.u.id)){$ses=s||$ses;return}$ses=s;$who();$F()});
const $begin=async()=>{const q=new URLSearchParams(location.search),g=k=>q.get(k)||"",token=g("token"),type=g("type"),tidy=()=>{try{history.replaceState(null,"",location.pathname+location.hash)}catch{}};
if(/^bbt_/.test(token)){tidy();
if(type==="recovery"){$need={token};$who({newPassword:true,notice:"Choose a new password."});$F();return}
await $act(async()=>{const b=await $raw(type==="signup"?"auth.verify":"auth.magic_confirm",{token});if(b.session)$in2(b);else{if($ses)$keep({...$ses,u:b.user});$who({notice:"Your email is confirmed."})}});return}
/*ONE*/
if($ses&&$ses.x-6e4<Date.now())await $renew().catch(()=>{})};
