const A=["pretty","large","big","small","tall","short","long","handsome"],C=["red","yellow","blue","green","pink","brown","purple","white"],W=["table","chair","house","bbq","desk","car","pony","cookie"];
let seed=1,id=1;const pick=l=>l[(seed=seed*16807%2147483647)%l.length];
export const make=(n,wrap=x=>x)=>{const o=new Array(n);for(let i=0;i<n;i++)o[i]=wrap({id:id++,label:`${pick(A)} ${pick(C)} ${pick(W)}`});return o};
