'use strict';
let key=0,mode=0,size=4,selected=0,filter='scale',nameOn=true,readId=0,readLine=null,readNames=true,readPos=true,clickOn=true,loop=false;
const shuffle=arr=>{let a=arr.slice();for(let j=a.length-1;j>0;j--){let i=Math.floor(Math.random()*(j+1));[a[i],a[j]]=[a[j],a[i]]}return a},pick=a=>a[Math.floor(Math.random()*a.length)];
function refresh(){endLine();render()}
function changeKey(k,m){let on=!!drone;endLine();stopDrone();key=k;mode=m;selected=0;if(on)startDrone(rootM(key));render()}
function keyBar(){
 return `<div class="actions"><label>Tónica${sel(keys.map((s,i)=>s+' · '+letters[i]),key,'changeKey(+this.value,mode)','Tónica')}</label><label>Escala o modo${sel(modeNames,mode,'changeKey(key,+this.value)','Escala')}</label></div>`
}
function pedalBtn(){return btn((drone?'Apagar pedal':'Pedal de '+nm(key)),'togglePedal()',drone?'on':'light','volume','id="drone"')}
function syncPedal(){let b=$('#drone');if(b){b.innerHTML=ico('volume',17)+(drone?'Apagar pedal':'Pedal de '+nm(key));b.classList.toggle('on',!!drone)}}
function togglePedal(){if(drone)stopDrone();else startDrone(rootM(key));syncPedal()}
function currentScale(){return scales[modeNames[mode]].concat(12).map(x=>rootM(key)+x)}
function neckView(){
 return `<div class="stack"><section class="panel stack"><div class="spread">${keyBar()}${link('Bajo de '+P.strings+' cuerdas','settings()')}</div><div class="actions">${[['scale','Escala'],['root','Tónica'],['all','Todas'],['hide','Sin pistas']].map(([v,s])=>chip(s,filter===v,`filter='${v}';refresh()`)).join('')}${chip(nameOn?'Mostrar grados':'Mostrar nombres',!nameOn,'nameOn=!nameOn;refresh()')}</div>
 ${fretboard(key,modeNames[mode],filter,nameOn)}
 <div class="callout" id="picked" aria-live="polite">Toca una cuerda en cualquier traste. La tónica está en verde y las cuerdas al aire aparecen a la izquierda.</div>
 <div class="actions">${transport('Escuchar escala','linePlay(currentScale(),[],{fret:true})')}${pedalBtn()}${btn('Ubicar notas',"begin('fret')",'','quiz')}</div>
 <small>La cuerda más aguda queda arriba. Cada columna avanza un semitono. Si el mástil no cabe en la pantalla, deslízalo de lado.</small></section>
 <section class="panel stack"><h3>Reto de posición</h3><p>Encuentra todas las posiciones de ${nm(key)}. Después elige «Sin pistas» y vuelve a buscarlas sin mirar los nombres. Escucha la diferencia entre dos octavas.</p></section></div>`
}
function harmonyView(){
 let name=modeNames[mode],s=scales[name],notes=spelled(key,name,P.letters),chords=chordData(key,name,size),c=chords[selected];
 let identity=['1','♭2','2','♭3','3','4','♭5','5','♭6','6','♭7','7'];
 return `<div class="stack"><section class="panel stack"><div class="spread">${keyBar()}${pedalBtn()}</div>
 <div class="notes">${s.map((v,i)=>`<button class="note" data-step="${i}" onclick="endLine();playOne(${rootM(key)+v})"><small>${i===3&&v===6?'♯4':identity[v]}</small><strong class="${!i?'green':''}">${notes[i]}</strong><small>${(s[i+1]??12)-v===1?'½ tono':(s[i+1]??12)-v===3?'1½ tonos':'1 tono'}</small></button>`).join('')}</div>
 <p>${scInfo[mode]}</p><small>La cifra superior compara el grado con la escala mayor. Abajo aparece la distancia hasta la siguiente nota. El pedal sostiene la tónica mientras tocas.</small>
 <div class="actions">${transport('Escuchar escala','linePlay(currentScale())')}${btn('Ver en el bajo',"go('neck')",'light','neck')}</div></section>
 ${comparePanel()}<section class="panel stack"><div class="spread"><h2>Acordes del tono</h2><div class="actions">${chip('Tríadas',size===3,'size=3;refresh()')}${chip('Séptimas',size===4,'size=4;refresh()')}</div></div>
 <div class="chords">${chords.map((x,i)=>`<button class="chord ${i===selected?'active':''}" data-degree="${i}" onclick="hearChord(${i})"><small>${x.deg}</small><strong>${x.name}</strong></button>`).join('')}</div>
 <div class="callout"><strong>${c.name} · ${c.notes.join(' – ')}</strong>${size===3?'Fundamental, tercera y quinta':'Fundamental, tercera, quinta y séptima'}. La tercera está a ${c.ints[1]} semitonos de la fundamental y la quinta a ${c.ints[2]}.</div>
 <div class="actions">${transport('Arpegio','arpeggio()')}${btn('Quiz de tonos',"begin('keys')",'light','quiz')}</div>
 <small>Las mayúsculas indican tercera mayor y las minúsculas, tercera menor. El símbolo ° indica disminuido, ø semidisminuido y + aumentado. En algunas escalas verás dos bemoles juntos. Bajan dos semitonos.</small></section>
 <section class="panel stack" id="cyclePanel"><div class="tiny">Práctica de jazz · ${keys[key]} mayor</div><h2>El ii–V–I</h2><p>Escucha cuatro compases y toca solo las fundamentales. El último acorde dura dos compases. Usa la misma secuencia en los doce tonos.</p><div class="notes">${[1,4,0,0].map((d,i)=>{let c=chordData(key,'Mayor')[d];return `<div class="note" data-step="${i}" data-cycle><strong>${c.name}</strong><small>${c.notes[0]}</small></div>`}).join('')}</div><div class="actions">${transport('Tocar ciclo','cycle()')}${chip('Repetir',loop,'loop=!loop;refresh()')}${btn('Siguiente tono','changeKey((key+5)%12,mode)','light')}</div>
 <div>${btn('Abrir la banda',"formId=0;go('combo')",'light','combo')}</div><small>El ciclo usa la escala mayor de la tónica elegida. Al iniciarlo se apaga la nota pedal.</small></section><div id="challenge">${toneChallenge()}</div></div>`
}
function hearChord(i){selected=i;refresh();linePlay([chordData(key,modeNames[mode],size)[i].m],[2],{noMark:true})}
function arpeggio(){let c=chordData(key,modeNames[mode],size)[selected];linePlay(c.m.map(m=>m-12),[],{noMark:true})}
function cycle(){stopDrone();syncPedal();let cs=chordData(key,'Mayor');linePlay([1,4,0,0].map(i=>cs[i].m),[4,4,4,4],{loop,click:true,cycle:true})}
function reading(){return readLine||readings[readId]}
function scoreView(){
 let [name,line,d,k]=reading();
 return `<div class="stack"><section class="panel stack"><div class="spread"><label>Ejercicio de lectura${sel(readings.map(s=>s[0]).concat(readLine?['Lectura nueva']:[]),readLine?readings.length:readId,'if(+this.value<readings.length){readId=+this.value;readLine=null;resetDrill();refresh()}','Ejercicio')}</label>${btn('Generar lectura','generateReading()','light','star')}</div>
 ${generator()}<div class="actions ${drill?'hidden':''}">${chip('Nombres',readNames,'readNames=!readNames;refresh()')}${chip('Cuerda y traste',readNames&&readPos,'readPos=readNames?!readPos:true;readNames=true;refresh()')}${chip('Clic',clickOn,'clickOn=!clickOn;refresh()')}${chip('Repetir',loop,'loop=!loop;refresh()')}</div>
 <div class="spread"><h3>${name}</h3><b class="green" id="countIn"></b></div>${score(line,d,!drill&&readNames,readPos,{key:k,touch:!drill,focus:drill?drillStep:null})}
 ${drillLabel()}${drillResult?`<div class="callout">${drillResult}</div>`:''}
 <div class="actions">${btn('Atril y tablatura','readingDesk()','light','desk')}${btn(drill?'Salir del reto':'Nombrar nota a nota','switchDrill()',drill?'light':'','quiz')}${btn('Tocar con mi bajo','readInstrument()','light','tuner')}</div>
 <div class="actions ${drill?'hidden':''}">${transport('Tocar con entrada','readPlay()')}${tempoButton()}${btn('Leer sin pistas',"begin('read')",'','quiz')}${btn('Imprimir','window.print()','light')}</div>
 <small>Cuenta cuatro clics antes de entrar. Lee de izquierda a derecha. La indicación La/3 significa cuerda La, tercer traste. La/0 significa La al aire. En el móvil puedes deslizar la partitura.</small></section>
 <div class="grid"><div class="panel stack"><h3>Clave de Fa</h3><p>Desde abajo, las líneas son <strong>Sol, Si, Re, Fa, La</strong>. Los espacios son <strong>La, Do, Mi, Sol</strong>. La cuarta línea pasa entre los dos puntos de la clave.</p><p>El bajo eléctrico suena una octava más grave que lo escrito. El símbolo ♯ sube un semitono, ♭ baja un semitono y ♮ cancela la alteración.</p></div><div class="panel stack"><h3>Cómo contar en 4/4</h3><p>Una redonda dura 4 pulsos, una blanca 2 y una negra 1. Dos corcheas comparten un pulso. El signo en zigzag de estos ejercicios pide un pulso de silencio.</p>${link('Estudiar las figuras',"go('lesson',6)")}</div></div></div>`
}
const ears=[['Dirección','Escucha dos sonidos. Decide si el segundo sube, baja o se queda en el mismo sitio.','dir'],['Intervalos','Compara una tercera menor, una tercera mayor, una quinta y una octava.','interval'],['Acordes','Distingue el color de las tríadas mayores, menores y disminuidas.','triad']];
const ivs=['Tercera menor','Tercera mayor','Quinta justa','Octava'],ivNum=[3,4,7,12];
function earView(){
 return `<div class="stack">${earPanel()}<section class="panel stack"><span class="tiny">Referencia · Do</span><h2>Escucha antes de adivinar</h2><p>Primero suena Do y después otra nota. Cántala antes de repetir el ejemplo. La distancia entre las dos se llama intervalo.</p><div class="notes">${ivs.map((s,i)=>`<button class="note" style="min-width:145px" onclick="linePlay([36,${36+ivNum[i]}],[],{bpm:75,clean:true})"><small>${ico('volume',17)} ${ivNum[i]} semitonos</small><b>${s}</b><small>Do · ${nm(36+ivNum[i])}</small></button>`).join('')}</div></section>
 <section class="panel">${ears.map(([s,d,k])=>`<button class="item" onclick="begin('${k}')"><span class="mini">${ico('headphones')}</span><div class="grow"><h3>${s}</h3><small>${d}</small></div>${ico('play',16)}</button>`).join('')}</section></div>`
}
const pedals=[['Compresor','Reduce la diferencia entre ataques fuertes y suaves.','lav'],['Chorus','Mezcla una copia con una ligera variación de afinación.','sky'],['Delay','Repite la nota como un eco cada 330 milisegundos.','ora']];
function fxView(){
 return `<div class="stack"><section class="panel stack"><h2>Tu sonido de práctica</h2><p>Los efectos procesan el bajo virtual. Prueba el mismo ejercicio con y sin efectos. Para estudiar precisión, empieza con el sonido limpio.</p><div class="actions">${transport('Probar en bucle','linePlay([33,40,45,null],[1,1,1,1],{loop:true})')}${btn('Limpio','preset(-1)','light')}${btn('Jazz suave','preset(0)','light')}${btn('Ambiental','preset(1)','light')}</div></section>
 <div class="trio fxrow">${pedals.map(([s,d,c],i)=>`<section id="fx${i}" style="--tone:var(--${c})" class="fx ${P.fx[i].on?'':'off'}"><div class="spread"><h2>${s}</h2><i class="led"></i></div><div style="min-height:72px">${d}</div><label>${i?'Mezcla':'Intensidad'} <b id="mix${i}">${P.fx[i].v}%</b><input type="range" aria-label="${s}" value="${P.fx[i].v}" oninput="mix(${i},+this.value)"></label>
 <button class="switch" aria-pressed="${P.fx[i].on}" onclick="toggleFx(${i})">${P.fx[i].on?'Encendido':'Apagado'}</button></section>`).join('')}</div>
 ${effectsPanel()}<section class="panel stack"><h3>Con tu HX Stomp XL</h3><p>Toca tu bajo real junto al ejercicio. Empieza con tu sonido limpio y añade compresión ligera si la necesitas. Deja el chorus y el eco para las notas largas. En Toca y escucha puedes elegir la entrada de tu instrumento. Los efectos procesan el bajo virtual. Los mandos MIDI opcionales solo reciben mensajes.</p><div class="actions">${btn('Practicar con nota pedal',"go('harmony')",'light','harmony')}</div></section></div>`
}
function mix(i,v){P.fx[i].v=v;$('#mix'+i).textContent=v+'%';fxUpdate();save()}
function toggleFx(i,value=!P.fx[i].on){
 let el=$('#fx'+i),b=el.querySelector('button');P.fx[i].on=value;el.classList.toggle('off',!value);b.textContent=value?'Encendido':'Apagado';b.setAttribute('aria-pressed',value);fxUpdate();save()
}
function preset(n){[0,1,2].forEach(i=>{let v=n===0?[43,0,0][i]:n===1?[25,37,24][i]:0;toggleFx(i,v>0);if(v){mix(i,v);$('#fx'+i+' input').value=v}})}
