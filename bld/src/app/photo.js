const $photo=(n,f)=>{n.onchange=async()=>{const q=n.files[0];n.value="";if(!q)return;
try{const p=await createImageBitmap(q),c=document.createElement("canvas"),g=c.getContext("2d");
let s=Math.min(1,1280/Math.max(p.width,p.height)),k=.86,u;
do{c.width=Math.max(1,Math.round(p.width*s));c.height=Math.max(1,Math.round(p.height*s));g.fillStyle="#fff";g.fillRect(0,0,c.width,c.height);g.drawImage(p,0,0,c.width,c.height);
u=c.toDataURL("image/jpeg",k);if(k>.5)k-=.12;else s*=.75}while(u.length>300000&&c.width>200);
f(u)}catch{$toast("That file could not be read as a picture")}}};
