'use strict';
// Isolated HTML integration checks, run in CI only. No network requests from the application.
const {JSDOM,VirtualConsole}=require('jsdom'),assert=require('node:assert/strict'),fs=require('node:fs');
const errors=[],vc=new VirtualConsole();
vc.on('jsdomError',err=>{errors.push(err.message);console.error(err.message.slice(0,300))});
const {window:w}=new JSDOM(fs.readFileSync('build/Pulso.html','utf8'),{
 runScripts:'dangerously',url:'https://pulso.invalid/',pretendToBeVisual:true,virtualConsole:vc,
 beforeParse(win){win.scrollTo=()=>{};win.HTMLElement.prototype.scrollIntoView=()=>{}}
});
const doc=w.document;
const find=s=>{let e=doc.querySelector(s);assert(e,'Missing '+s);return e};
const button=t=>{let e=[...doc.querySelectorAll('button')].find(x=>x.textContent.trim()===t);assert(e,'Missing button '+t);e.click()};
const event=(el,k)=>el.dispatchEvent(new w.Event(k,{bubbles:true,cancelable:true}));
const ctrl=(el,key)=>el.dispatchEvent(new w.KeyboardEvent('keydown',{key,ctrlKey:true,bubbles:true,cancelable:true}));
async function main(){
 assert.equal(errors.length,0);
 for(let name of ['Partituras','Armaduras y escalas','Academia','Toca y escucha','Atril','Ritmo','Armonía','Banda de jazz','Diapasón','Oído musical','Pedalera','Afinador','Quizzes','Mi ruta','Progreso','Inicio','Guía y fuentes']){
  button(name);assert(find('#view').textContent.length>50,name);
  let ids=Array.from(doc.querySelectorAll('[id]'),x=>x.id);assert.equal(ids.length,new Set(ids).size,name+' duplicate IDs');
 }
 button('Partituras');let txt=find('svg .scoretext');
 assert.equal(w.getComputedStyle(txt).userSelect,'none');
 assert(!event(txt,'selectstart'));assert(!event(txt,'copy'));assert(!ctrl(txt,'a'));assert(!ctrl(txt,'c'));
 assert(!event(find('#view button'),'copy'));assert(!event(find('#view p'),'selectstart'));
 button('Progreso');let note=find('#journal');note.focus();note.value='Mi bitácora';
 assert.equal(w.getComputedStyle(note).userSelect,'text');assert(event(note,'copy'));assert(event(note,'selectstart'));assert(ctrl(note,'a'));assert(ctrl(note,'c'));
 button('Guardar nota');assert(find('#view').textContent.includes('Mi bitácora'));
 button('Armaduras y escalas');button('Entrenar');button('Empezar serie');await new Promise(resolve=>setTimeout(resolve,230));
 find('.fastChoices button').click();assert(find('#view').textContent.includes('ms'));find('.fastChoices button.yes');button('Salir');button('Construir');button('Armonizar');button('Resultados');button('Entender');
 let picker=find('select[aria-label="Armadura"]');picker.value='14';picker.dispatchEvent(new w.Event('change'));assert(find('#view').textContent.includes('Do♯ mayor'));
 button('Academia');find('#view .item').click();assert(find('#view').textContent.includes('Lo entiendo'));
 button('Abrir en atril');find('.tabRow');button('Sin ayudas');assert(!doc.querySelector('.tabRow'));
 let xml='<score-partwise><part id="p"><measure><attributes><divisions>2</divisions><key><fifths>1</fifths></key><time><beats>4</beats><beat-type>4</beat-type></time></attributes><note><pitch><step>F</step><alter>1</alter><octave>3</octave></pitch><duration>4</duration></note><note><rest/><duration>2</duration></note><note><pitch><step>G</step><octave>3</octave></pitch><duration>2</duration></note></measure></part></score-partwise>';
 let score=w.parseXML(xml,true);assert.equal(score.line.join(),'42,,43');assert.equal(score.d.join(),'2,1,1');assert.equal(score.f,1);
 assert.throws(()=>w.parseXML('<score-partwise/>',true));
 button('Banda de jazz');button('Añadir');assert(find('#editor').textContent.includes('1 · '));button('Practicar esta línea');find('#takeNotice');
 button('Inicio');button('Entrenar');assert(find('#view').textContent.includes('Reconocimiento rápido'));
 assert.deepEqual(errors,[]);console.log('PASS DOM | 17 sections, selections blocked on staff and controls, journal editable, quick series, 7 sharps, academy, TAB, MusicXML and progression builder');
}
main().catch(err=>{console.error(err);process.exitCode=1}).finally(()=>w.close());
