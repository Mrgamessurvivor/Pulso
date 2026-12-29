'use strict';
// Build a portable page from the same local resources as the preview server.
const {resource,index}=require('./server.cjs');
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const data=(file,type)=>'data:'+type+';base64,'+resource('/'+file).toString('base64');
const logo=data('pulso.svg','image/svg+xml');
const css=resource('/apple.css').toString()
 .replaceAll('url(pulso.png)','url('+data('pulso.png','image/png')+')')
 .replace(/url\((Inter-\d+\.woff2)\)/g,(_,file)=>'url('+data(file,'font/woff2')+')');
let html=index.replace('href="pulso.svg"','href="'+logo+'"')
 .replace('<link rel="stylesheet" href="styles.css">',()=>'<style>'+resource('/styles.css')+'</style>')
 .replace('<link rel="stylesheet" href="apple.css">',()=>'<style>'+css+'</style>');
const hashes=[];
for(const [tag,file] of [...html.matchAll(/<script src="([^"]+)"><\/script>/g)]){
 const js=resource('/'+file).toString().replaceAll('pulso.svg',logo).replace(/<\/script/ig,'<\\/script').replace(/\r\n?/g,'\n');
 new (require('node:vm').Script)(js,{filename:file});
 hashes.push("'sha256-"+crypto.createHash('sha256').update(js).digest('base64')+"'");
 html=html.replace(tag,()=>'<script>'+js+'</script>');
}
if(hashes.length<20||html.includes('<script src=')||!html.includes('data:image/png;base64,'))throw Error('Faltan recursos web');
const csp="default-src 'none'; script-src "+hashes.join(' ')+"; style-src 'unsafe-inline'; font-src data:; img-src data: blob:; media-src blob: data:; worker-src blob:; base-uri 'none'; form-action 'none'";
html=html.replace('<meta charset="utf-8">','<meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="'+csp+'">')
 .replace('</html>',()=>'\n<!--\n'+[resource('/OFL-Inter.txt'),fs.readFileSync(path.join(__dirname,'../LICENSE')),fs.readFileSync(path.join(__dirname,'../native/assets/trio/CREDITOS.txt'))].join('\n').replaceAll('--','—')+'\n--></html>');
const out=path.resolve(process.argv[2]||'Pulso.html');
fs.writeFileSync(out,html,'utf8');
console.log('Pulso web',out,hashes.length,'scripts');
