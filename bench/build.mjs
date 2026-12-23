// Builds the same app five ways. Run from this folder: npm install && node build.mjs
import {build} from "esbuild";import {compile} from "svelte/compiler";import * as babel from "@babel/core";import {readFileSync as R,writeFileSync as W,mkdirSync} from "fs";import {execFileSync} from "child_process";import {gzipSync} from "zlib";
execFileSync("../bld/target/release/bld",["build","src/bold.bold","out/bold"]);
const bold=R("out/bold/index.html","utf8");const css=bold.match(/<style>([\s\S]*?)<\/style>/)[1];
const svelte={name:"svelte",setup(b){b.onLoad({filter:/\.svelte$/},a=>({contents:compile(R(a.path,"utf8"),{filename:a.path,dev:false}).js.code}))}};
const rc={name:"rc",setup(b){b.onLoad({filter:/reactc\.jsx$/},a=>({contents:babel.transformSync(R(a.path,"utf8"),{plugins:["babel-plugin-react-compiler"],presets:[["@babel/preset-react",{runtime:"automatic",development:false}]],filename:a.path}).code,loader:"js"}))}};
const size={};
for(const[n,f]of[["react","react.jsx"],["reactc","reactc.jsx"],["svelte","svelte.js"],["vanilla","vanilla.js"]]){
 const r=await build({entryPoints:["src/"+f],bundle:true,minify:true,format:"iife",write:false,jsx:"automatic",define:{"process.env.NODE_ENV":'"production"'},plugins:[svelte,rc],conditions:["browser","production"]});
 const js=r.outputFiles[0].text;size[n]=[js.length,gzipSync(js,{level:9}).length];mkdirSync("out/"+n,{recursive:true});
 W(`out/${n}/index.html`,`<!DOCTYPE html><html lang="en"><head><meta charset="UTF-8"><style>${css}</style></head><body><div class="b-brand"><b>BENCH</b></div><main class="b-page" id="app"></main><script>${js.replace(/<\/script/g,"<\\/script")}</script></body></html>`)}
const bj=bold.match(/<script>([\s\S]*?)<\/script>/)[1];size.bold=[bj.length,gzipSync(bj,{level:9}).length];
console.log(size);W("out/size.json",JSON.stringify(size));
