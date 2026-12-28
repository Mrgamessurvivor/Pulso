'use strict';
let readKey=0,readLevel=0,readRange=2,drill=false,drillStep=0,drillMiss=0,drillResult='',readMic=null;
const levels=['Por grados','Saltos y blancas','Corcheas y silencios'];
function onPaper(m,k){
 const i=scales.Mayor.indexOf(pc(m-k)),j=abc.indexOf(letters[k][0]),start=rootM(k);
 let oct=Math.floor(start/12)-2+Math.floor((m-start)/12);
 return {step:oct*7+j+i-4,name:spelled(k,'Mayor',P.letters)[i],letter:spelled(k,'Mayor',true)[i]}
}
function paperNote(m,o={}){
 if(m===null)return {step:4,name:'—',acc:''};
 if(o.f!=null){
  let a=keyInfo(o.f),t=a.pitches.find(x=>x.p===pc(m))||{j:abc.indexOf(letters[pc(m)][0]),d:letters[pc(m)].length===1?0:-1};
  if(o.spell?.[m])t=o.spell[m];
  let j=t.j,d=t.d;return {step:((m-base[j]-d)/12-2)*7+j-4,name:pitchName(j,d),acc:glyph(d)}
 }
 let keyOn=Number.isInteger(o.key),sharp=o.sharp&&pc(m)===8;
 let d=keyOn?onPaper(m,o.key):{step:staffStep(m)-(sharp?1:0),name:sharp?(P.letters?'G♯':'Sol♯'):nm(m),letter:sharp?'G♯':letters[pc(m)]};
 d.acc=d.letter.slice(1);return d
}
function newReading(k,level,bars){
 let root=rootM(k),pool=[];if(P.strings>=5&&root-12>=23&&Math.random()<.4)root-=12;for(let n=openStrings()[0];n<=(P.strings===6?60:55);n++)if(scales.Mayor.includes(pc(n-k)))pool.push(n);
 let i=pool.indexOf(root),line=[],dur=[];
 for(let b=0;b<bars;b++){
  let pattern=level===0?[1,1,1,1]:level===1?pick([[2,1,1],[1,1,2],[2,2],[1,1,1,1]]):pick([[.5,.5,1,1,1],[1,-1,.5,.5,1],[.5,.5,-1,.5,.5,1],[1,.5,.5,2]]);
  for(let d of pattern){
   if(line.length)i=Math.max(0,Math.min(pool.length-1,i+pick(level?[-2,-1,1,2]:[-1,1])));
   line.push(d<0?null:pool[i]);dur.push(Math.abs(d))
  }
 }
 return [keys[k]+' mayor · '+levels[level],line,dur,k]
}
function generateReading(){readLine=newReading(readKey,readLevel,readRange);resetDrill();refresh()}
function generator(){
 return `<details id="readConfig" class="noPrint" ${readLine&&!drill?'open':''}><summary>Personalizar la lectura</summary><div class="actions">
 <label>Tonalidad${sel(keys.map(x=>x+' mayor'),readKey,'readKey=+this.value;generateReading()','Tonalidad de lectura')}</label>
 <label>Dificultad${sel(levels,readLevel,'readLevel=+this.value;generateReading()','Dificultad de lectura')}</label>
 <label>Compases${sel(['2','4','8'],[2,4,8].indexOf(readRange),'readRange=[2,4,8][this.value];generateReading()','Compases')}</label>
 ${btn('Generar','generateReading()','light','repeat')}</div><p>El primer signo de cada altura aparece junto a la nota para que puedas leer sin memorizar la armadura. En una misma altura, el signo sigue vigente hasta la barra.</p></details>`
}
function resetDrill(){drill=false;drillStep=0;drillMiss=0;drillResult=''}
function switchDrill(){let old=drill;resetDrill();drill=!old;skipRests();refresh()}
function skipRests(){let notes=reading()[1];while(drillStep<notes.length&&notes[drillStep]==null)drillStep++}
function trackPaper(i){
 let note=document.querySelector('.score [data-step="'+i+'"]');
 if(!note)return;note.classList.add('now');
 if(!note.getBoundingClientRect)return;
 let frame=note.closest('.score'),p=note.getBoundingClientRect(),outer=frame.getBoundingClientRect();
 if(p.right>outer.right-5||p.left<outer.left+5)frame.scrollLeft+=p.left-outer.left-outer.width*.4;
 if(drill&&(p.bottom<50||p.top>window.innerHeight*.62))frame.scrollIntoView({block:'center'})
}
function drillLabel(){
 let [,line,,k]=reading();
 if(!drill)return '';
 let opts=Number.isInteger(k)?spelled(k,'Mayor',P.letters):[...new Set(line.filter(n=>n!=null).map(nm).concat(base.map(nm)))].sort((a,b)=>(P.letters?letters:keys).indexOf(a)-(P.letters?letters:keys).indexOf(b));
 return `<div class="callout"><strong>Nota ${line.slice(0,drillStep+1).filter(n=>n!=null).length} de ${line.filter(n=>n!=null).length} · <span id="misses">${drillMiss} errores</span></strong><span aria-live="polite" id="drillHint">Nombra la nota resaltada. Saltamos los silencios.</span></div><div class="actions">${opts.map(n=>btn(n,`readAnswer('${n}')`,'light')).join('')}</div>`
}
function readAnswer(name){
 if(!drill)return;
 let [,line,,k]=reading(),m=line[drillStep],right=paperNote(m,{key:k}).name;
 if(name!==right){drillMiss++;$('#misses').textContent=drillMiss+(drillMiss===1?' error':' errores');$('#drillHint').textContent='Prueba de nuevo. '+(drillMiss>1?'Busca '+right+' en '+positions(m)+'.':'Mira las líneas, los espacios y el signo delante de la nota.');return}
 playOne(m);drillStep++;skipRests();
 if(drillStep===line.length){drill=false;drillResult='Lectura completa · '+line.filter(n=>n!=null).length+' notas · '+drillMiss+(drillMiss===1?' error.':' errores.')}
 refresh()
}
function readInstrument(){readMic=reading();resetDrill();go('tuner')}
function returnReading(){readMic=null;go('score')}
function readPlay(){let [,line,d]=reading();linePlay(line,d,{click:clickOn,loop,count:true,step:trackPaper})}
