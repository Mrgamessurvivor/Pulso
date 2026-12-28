'use strict';
const sol=['Do','Re','Mi','Fa','Sol','La','Si'],abc=['C','D','E','F','G','A','B'],base=[0,2,4,5,7,9,11];
const keys=['Do','Re♭','Re','Mi♭','Mi','Fa','Sol♭','Sol','La♭','La','Si♭','Si'],letters=['C','D♭','D','E♭','E','F','G♭','G','A♭','A','B♭','B'];
const tunings={4:[28,33,38,43],5:[23,28,33,38,43],6:[23,28,33,38,43,48]};
const scales={
 'Mayor':[0,2,4,5,7,9,11],'Menor natural':[0,2,3,5,7,8,10],'Menor armónica':[0,2,3,5,7,8,11],
 'Dórico':[0,2,3,5,7,9,10],'Frigio':[0,1,3,5,7,8,10],'Lidio':[0,2,4,6,7,9,11],'Mixolidio':[0,2,4,5,7,9,10],'Locrio':[0,1,3,5,6,8,10]
};
const scInfo=['Dos pasos cortos entre 3 y 4 y entre 7 y 8. La tónica se siente como casa.','Tercera, sexta y séptima menores. También se llama modo eólico.','Sube el séptimo grado de la menor natural para crear tensión hacia la tónica.','Color menor con sexta mayor. Escucha los grados 3 y 6 sobre el pedal.','Color menor con segunda menor. El paso inicial es de un solo traste.','Color mayor con cuarta aumentada. Compara el cuarto grado con el de la escala mayor.','Color mayor con séptima menor. Puedes usarlo sobre un dominante sin alteraciones.','La segunda es menor y la quinta es disminuida. Prueba los grados 1, 3, 5 y 7.'];
const modeNames=Object.keys(scales),pc=m=>(m%12+12)%12,openStrings=()=>tunings[P.strings],nm=m=>m==null?'Silencio':(P.letters?letters:keys)[pc(m)],rootM=k=>k<7?36+k:24+k;
function spelled(k,mode,eng=false){
 let start=abc.indexOf(letters[k][0]);
 return scales[mode].map((s,i)=>{
  let n=(start+i)%7,delta=pc(k+s-base[n]+6)-6;
  return (eng?abc:sol)[n]+(delta<0?'♭':'♯').repeat(Math.abs(delta))
 })
}
function chordData(k,mode,size=4){
 let s=scales[mode],ns=spelled(k,mode,true),full=spelled(k,mode,P.letters);
 return s.map((v,i)=>{
  let degrees=Array.from({length:size},(_,j)=>i+2*j),ints=degrees.map(j=>s[j%7]+12*Math.floor(j/7)-v),mi=ints[1]===3,dim=ints[2]===6,aug=ints[2]===8,
   suffix=size===3?dim?'°':aug?'+':mi?'m':'':dim?(ints[3]===9?'°7':'m7♭5'):aug?'+maj7':mi?(ints[3]===11?'m(maj7)':'m7'):ints[3]===11?'maj7':'7',
   roman=['I','II','III','IV','V','VI','VII'][i];if(mi)roman=roman.toLowerCase();
  return {name:ns[i]+suffix,deg:roman+(dim?size===4&&ints[3]===10?'ø':'°':aug?'+':''),notes:degrees.map(j=>full[j%7]),m:ints.map(t=>48+pc(k+v)+t),ints}
 })
}
function positions(m){
 if(m==null)return 'Silencio';
 let choices=openStrings().map((s,i)=>({s,i,f:m-s})).filter(x=>x.f>=0&&x.f<=15).sort((a,b)=>a.f-b.f);
 let c=choices[0];return c?nm(c.s)+' · '+(c.f||'aire'):''
}
function fretboard(k,mode,filter='scale',nameOn=true){
 let s=scales[mode],names=spelled(k,mode,P.letters),strings=openStrings().slice().reverse();
 return `<div class="fretwrap"><div class="neck">${Array.from({length:13},(_,i)=>`<div class="fretno">${i===0?'Aire':i}</div>`).join('')}
 ${strings.map((m,i)=>Array.from({length:13},(_,f)=>{
  let note=m+f,j=s.indexOf(pc(note-k)),name=names[j]||nm(note),show=filter==='all'||filter==='scale'&&j>=0||filter==='root'&&j===0||f===0,
  label=`Cuerda ${i+1} · ${nm(m)} · ${f?'traste '+f:'al aire'} · ${name}`;
  return `<button title="${label}" aria-label="${label}" data-midi="${note}" onclick="touchFret(this,${note})" style="--w:${1+i*.54}px" class="fret ${!f?'open':''} ${!show?'off':''} ${!j?'root':''}"><span>${nameOn||!f?name:j<0?name:j+1}</span></button>`
 }).join('')).join('')}
 ${Array.from({length:13},(_,i)=>`<div class="fretno">${[3,5,7,9].includes(i)?'•':i===12?'••':''}</div>`).join('')}</div></div>`
}
function touchFret(b,m){
 endLine();playOne(m);b.classList.add('lit');$('#picked').textContent=b.title+' · '+(440*2**((m-69)/12)).toFixed(1)+' Hz'
}
// Staff steps are diatonic positions relative to the written G2 on the bottom line.
// A bass sounds one octave below its written pitch.
function staffStep(m){
 let letter=abc.indexOf(letters[pc(m)][0]);return (Math.floor(m/12)-2)*7+letter-4
}
function score(line,dur=[],show=true,where=false,o={}){
 let unit=o.meter==='6/8'||o.meter==='3/4'?3:4,hasSig=Number.isInteger(o.f),extra=hasSig?Math.abs(o.f)*17:0;
 let parts=[],part=[],t=0;line.forEach((m,i)=>{let d=dur[i]||1;if(t>=unit){parts.push(part);part=[];t=0}part.push({m,d,i,t});t+=d});if(part.length)parts.push(part);
 let html='',single=Number.isInteger(o.focus);
 for(let b=0;b<parts.length;b+=single?1:2){
  if(single&&!parts[b].some(n=>n.i===o.focus))continue;
  let bars=parts.slice(b,b+(single?1:2)),w=(bars.length===1?455:758)+extra,span=(w-88-extra)/bars.length;
  let rows=bars.flat(),top=Math.min(...rows.map(x=>paperNote(x.m,o).step)),high=Math.max(...rows.map(x=>paperNote(x.m,o).step)),
  y0=92+Math.max(0,high-9)*6,low=y0+Math.max(36,-top*6+17),h=low+(show?where?47:26:0);
  let path=`<g stroke="#424445" stroke-width="1.2">${[0,1,2,3,4].map(j=>`<path d="M10 ${y0-j*12}H${w-10}"/>`).join('')}</g>
  <g transform="translate(17 ${y0-36})" fill="#121619"><path d="M4 1C4-12 28-14 28 0C28 15 13 27 1 33C12 24 21 13 21 0C21-11 7-11 6-2A5 5 0 1 1 4 1Z"/><circle cx="33" cy="-6" r="2.2"/><circle cx="33" cy="6" r="2.2"/></g>
  <g font-family="Georgia,serif" font-weight="bold" font-size="29" fill="#141616" text-anchor="middle"><text x="${66+extra}" y="${y0-25}">${o.meter?.[0]||4}</text><text x="${66+extra}" y="${y0-1}">${o.meter?.[2]||4}</text></g>${hasSig?signatureMarks(o.f,55,y0):''}`;
  bars.forEach((bar,j)=>{
   let x0=78+j*span+extra,acc=new Map();
   if(hasSig)for(let step=-12;step<=24;step++)acc.set(step,glyph(keyInfo(o.f).acc[mod7(step+4)]));
   if(o.volta&&[1,3].includes(b+j))path+=`<path stroke="#15191b" fill="none" d="M${x0} 19v-14h${span-6}"/><text x="${x0+5}" y="18" font-size="12">${b+j===1?'1.':'2.'}</text>`;
   if(o.volta&&b+j===1)path+=`<g fill="#142124"><circle cx="${x0+span-8}" cy="${y0-18}" r="2"/><circle cx="${x0+span-8}" cy="${y0-30}" r="2"/><path stroke="#15191b" d="M${x0+span-3} ${y0}v-48"/></g>`;
   let many=bar.length>5;
   bar.forEach(({m,d,i,t},a)=>{
    let x=x0+(many?24:36)+(span-(many?36:48))*t/unit,
     info=paperNote(m,o),step=info.step,y=y0-step*6,up=step<4,dir=up?-1:1,stemX=x+(up?7:-7),stemY=y+dir*34;
    let glyph='';
    if(m==null)glyph=`<path transform="translate(${x-5} ${y-18})" d="M1 0L12 12L6 20L12 28Q0 23 6 37Q-5 27 4 24L9 25L0 15L6 9Z" stroke="none"/>`;
    else{
     if(step<0||step>8)for(let l=step<0?-2:10;step<0?l>=step:l<=step;l+=step<0?-2:2)glyph+=`<path d="M${x-13} ${y0-6*l}h26" stroke-width="1.3"/>`;
     if((acc.get(step)||'')!==info.acc){
      glyph+=`<text x="${x-23}" y="${y+5}" font-size="23" stroke="none">${info.acc||'♮'}</text>`;acc.set(step,info.acc)
     }
     glyph+=`<ellipse cx="${x}" cy="${y}" rx="${d===4?8.5:7}" ry="4.8" stroke-width="${d>=2?2.7:1.4}" transform="rotate(${d===4?0:-20} ${x} ${y})" ${d>=2?'fill="#f6f5ef"':''}/>`;
     if(d<4)glyph+=`<path d="M${stemX} ${y}V${stemY}" stroke-width="1.8"/>`;
     if(d<=.5)glyph+=`<path transform="translate(${stemX} ${stemY}) scale(1 ${up?1:-1})" d="M0 0Q16 10 7 23Q11 11 0 7Z"/>`;
    }
    if(m==null&&d===.5)glyph=`<path fill="none" stroke-width="2" d="M${x-5} ${y-6}q5 4 11 0l-9 17"/><circle cx="${x-4}" cy="${y-7}" r="3"/>`;
    if(m==null&&d>=2)glyph=`<rect x="${x-7}" y="${y- (d===4?12:6)}" width="14" height="6"/>`;
    if(d===1.5||d===3)glyph+=`<circle cx="${x+13}" cy="${y-(step%2?0:5)}" r="1.9"/>`;
    if(o.ties?.includes(i))glyph+=`<path fill="none" stroke-width="2" d="M${x+6} ${y+8}q${span*d/unit/2-6} 14 ${span*d/unit-12} 0"/>`;
    if(show)glyph+=`<text class="scoretext" x="${x}" y="${low+11}" text-anchor="middle">${info.name}</text>`;
    if(show&&where&&m!=null)glyph+=`<text font-family="Arial" font-size="${many?10:12}" stroke="none" text-anchor="middle" x="${x}" y="${low+31}">${(o.pos?.[i]||positions(m)).replace('aire','0').replace(' · ','/')}</text>`;
    path+=`<g data-step="${i}" ${o.touch&&m!=null?`class="playNote" role="button" tabindex="0" aria-label="Oír nota ${i+1}" onclick="endLine();playOne(${m});trackPaper(${i})" onkeydown="if(event.key===\'Enter\')this.dispatchEvent(new Event(\'click\'))"`:''} fill="#131517" stroke="#131517">${glyph}</g>`
   });
   path+=`<path d="M${x0+span} ${y0}v-48" stroke="#131517" stroke-width="1.6"/>`
  });
  html+=`<div class="score ${bars.length>1?'long':''}"><svg role="img" aria-label="Pentagrama en clave de Fa, compás de ${o.meter||'4/4'}" viewBox="0 0 ${w} ${h}">${path}</svg></div>`
 }
 return html
}
const readings=[
 ['Primeras notas',[33,33,38,38,43,38,33,28],[]],
 ['Líneas y espacios',[31,35,38,41,45,43,40,36],[]],
 ['Blancas y redondas',[36,38,40,41],[2,1,1,4]],
 ['Corcheas y silencios',[36,36,null,38,40,36,33,35,null,36],[.5,.5,1,.5,.5,1,1,1,1,1]],
 ['Cromatismos',[38,39,40,41,43,44,45,46],[]],
 ['Walking bass',course[20].line,[]],['Cuatro compases',course[23].line,[]]
];
