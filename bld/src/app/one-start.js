$account.one=()=>$act(async()=>{const b64=b=>btoa(String.fromCharCode(...b)).replace(/\+/g,"-").replace(/\//g,"_").replace(/=+$/,""),word=n=>b64(crypto.getRandomValues(new Uint8Array(n)));
const verifier=word(48),state=word(24),nonce=word(24),hash=new Uint8Array(await crypto.subtle.digest("SHA-256",new TextEncoder().encode(verifier)));
localStorage.setItem($BS+":one",JSON.stringify({state,nonce,verifier,at:Date.now(),back:location.hash.slice(1)}));
location.href=$O.page+"?"+new URLSearchParams({client_id:$O.id,redirect_uri:$here(),response_type:"code",scope:"openid profile email",state,nonce,code_challenge:b64(hash),code_challenge_method:"S256"})});
