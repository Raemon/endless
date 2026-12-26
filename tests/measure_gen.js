// Time and size of what the generator makes, in WebAssembly: node measure_gen.js [site directory]
const fs=require('fs');const dir=(process.argv[2]||__dirname+"/../site");eval(fs.readFileSync(dir+'/shape.js','utf8').replace(/const /g,'var '));
const b=Buffer.from(fs.readFileSync(dir+'/generator.js','utf8').match(/"(.*)"/)[1],'base64');
(async()=>{const {instance:{exports:g}}=await WebAssembly.instantiate(b);const fl=i=>g.flen(i);
const T={};const run=(n,f,size)=>{const t=performance.now();f();const d=performance.now()-t;const q=T[n]||={n:0,ms:0,max:0,size:0,big:0};q.n++;q.ms+=d;q.max=Math.max(q.max,d);const s=size();q.size+=s;q.big=Math.max(q.big,s)};
for(const seed of [7,12]){g.init(seed,...Array(8).fill(-1));for(let k=0;k<3;k++)g.chunk(k,0,96,48,0);
for(let i=-3;i<4;i+=2)for(let j=-3;j<4;j+=2){for(let s=0;s<6;s++)for(let o=0;o<2;o++)run('species'+s,()=>g.species(i,j,s,o,.72),()=>g.leaves?g.ilen(0)/3:fl(0)/36);
 if(g.leaves)for(let s=0;s<5;s++){run('leaves full',()=>g.leaves(i,j,s,0,0),()=>g.blen());run('leaves far',()=>g.leaves(i,j,s,0,2),()=>g.blen())}
 for(let r=0;r<2;r++)run('fauna'+r,()=>g.fauna(i,j,r,0),()=>(fl(0)+fl(1)+fl(2)+fl(3)+(g.leaves?fl(4):0))/21);
 run('person',()=>g.person?g.person(i,j,i*31+j):g.creature(9,i*31+j,i,j),()=>fl(0)/21)}
 for(let i=0;i<3;i++)for(let j=0;j<3;j++){run('chunk0',()=>g.chunk(i,j,96,48,0),()=>fl(4)/12);run('chunk1',()=>g.chunk(i>>1,j>>1,192,48,1),()=>fl(4)/12)}}
for(const [k,q] of Object.entries(T))console.log(k.padEnd(10),'mean ms',(q.ms/q.n).toFixed(2),'max',q.max.toFixed(2),' mean size',(q.size/q.n).toFixed(0),'max',q.big.toFixed(0));console.log('wasm bytes',b.length)})()
