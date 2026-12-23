if(g("code")&&g("state")){let p=null;try{p=JSON.parse(localStorage.getItem($BS+":one"));localStorage.removeItem($BS+":one")}catch{}tidy();
if(p&&p.back)location.hash=p.back;
if(p&&p.state===g("state")&&Date.now()-p.at<9e5){
await $act(async()=>{const r=await fetch($O.token,{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({grant_type:"authorization_code",code:g("code"),code_verifier:p.verifier,client_id:$O.id,redirect_uri:$here()})}),t=await r.json().catch(()=>({}));
if(!r.ok||!t.id_token)throw new Error(t.error_description||t.error||"BOLD One did not finish the sign-in");$in2(await $raw("auth.bold_one",{id_token:t.id_token,nonce:p.nonce}))});return}
$who({error:"That sign-in took too long or started in another browser. Try again."});$F();return}
