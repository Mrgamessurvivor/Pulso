'use strict';
// Vista web de Pulso. Solo accede a los recursos del proyecto enumerados aquí.
const http=require('node:http'),fs=require('node:fs'),path=require('node:path');
const port=require.main===module ? Number(process.argv[2]||4173) : 4173;
if(!Number.isInteger(port)||port<1024||port>65535) throw Error('Puerto no válido');
const base=path.join(__dirname,'..','dist');
const sources=new Map();
const add=(url,file)=>sources.set('/'+url,file);
const original=fs.readFileSync(path.join(base,'index.html'),'utf8');
for(const [,name] of original.matchAll(/<script src="([a-z]+\.js)"><\/script>/g)) add(name,path.join(base,name));
for(const name of ['pulso.png','styles.css']) add(name,path.join(base,name));
for(const name of ['apple.css','theme.js','actions.js','interface.js','OFL-Inter.txt','Inter-400.woff2','Inter-500.woff2','Inter-600.woff2'])add(name,path.join(__dirname,name));
add('pulso.svg',path.join(base,'..','docs','pulso.svg'));
const types={'.js':'text/javascript; charset=utf-8','.css':'text/css; charset=utf-8','.png':'image/png','.svg':'image/svg+xml','.woff2':'font/woff2','.txt':'text/plain'};
const index=original.replace(/<link rel="icon".*?>/,'<link rel="icon" href="pulso.svg"><script src="theme.js"></script>')
.replace('</head>','<link rel="stylesheet" href="apple.css"></head>')
.replace(' onclick=', ' data-click=').replace('</body>','<dialog id="finder" aria-labelledby="finder-head"></dialog><div id="flyout" hidden></div><div id="paper-copy"></div><script src="actions.js"></script><script src="interface.js"></script></body>')
.replace(/Pulso · v\d+\.\d+\.\d+(?=<\/a>)/,'$& · Web');
const csp="default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self' blob: data:; media-src 'self' blob: data:; connect-src 'self'; worker-src 'self' blob:; frame-ancestors 'none'; base-uri 'none'; form-action 'none'";
function resource(url){
 const file=sources.get(url),home=url==='/'||url==='/index.html';
 let payload=home?index:fs.readFileSync(file);
 if(!home&&file.startsWith(base+path.sep)&&url.endsWith('.js')){
  // Los controles antiguos se conectan mediante el catálogo cerrado de actions.js.
  payload=payload.toString().replace(/\bon(click|change|input|pointerdown|keydown)=/g,'data-$1=')
    .replace(/data-(\w+)="\$\{act\}"/g,'data-$1="\${escapeHTML(act)}"');
  if(url==='/ensemble.js'){
    const dir=path.join(__dirname,'..','native','assets','trio');
    const parts=fs.readdirSync(dir).filter(f=>/^\d\d\.pcm$/.test(f)).sort();
    if(!parts.length)throw Error('Faltan los instrumentos');
    const data=parts.map(f=>fs.readFileSync(path.join(dir,f)).toString('base64'));
    payload=payload.replace('const recordedParts=[];',()=> 'const recordedParts='+JSON.stringify(data)+';')
  }
  if(url==='/practice.js')payload=payload.replace(/drawHeader\(\);render\(\);\s*$/,'');
 }
 return payload
}
module.exports={index,resource};
function serve(req,res){
 const host=req.headers.host;
 if(!['localhost','127.0.0.1','[::1]'].some(name=>host===name+':'+port)||!['GET','HEAD'].includes(req.method)){res.writeHead(403);res.end();return}
 const url=req.url.split('?')[0];
 const file=sources.get(url),home=url==='/'||url==='/index.html';
 if(!home&&!file){res.writeHead(404);res.end();return}
 try{
 const payload=resource(url);
 res.writeHead(200,{'Content-Type':home?'text/html; charset=utf-8':types[path.extname(file)],'Content-Security-Policy':csp,'X-Content-Type-Options':'nosniff','Referrer-Policy':'no-referrer','Cache-Control':url.endsWith('.woff2')||url.endsWith('.png')?'private, max-age=3600':'no-store'});
 res.end(req.method==='HEAD'?undefined:payload)
 }catch(err){res.writeHead(500);res.end('Recurso no disponible');console.error(err.message)}
}
if(require.main===module)for(const host of ['127.0.0.1','::1']){
 const srv=http.createServer(serve);
 srv.on('error',err=>{if(host==='::1'&&err.code==='EAFNOSUPPORT')return;console.error(err.message);process.exit(1)});
 srv.listen({host,port,ipv6Only:true},()=>console.log('Pulso',host,port));
}
