let $ask=null;const $ios=/iP(hone|ad|od)/.test(navigator.userAgent)||navigator.platform==="MacIntel"&&navigator.maxTouchPoints>1;
const $install=()=>{if($ask){const a=$ask;$ask=null;$can(false);a.prompt().catch(()=>{})}else if($ios)$toast("Tap Share, then Add to Home Screen.","OK",()=>{});else $toast("Look for Install in your browser's menu.")};
