'use strict';
const fs=require('node:fs'),vm=require('node:vm'),assert=require('node:assert/strict');
const {env,ctx,noop}=require('./check.cjs');
const script=fs.readFileSync('build/Pulso.html','utf8');
async function runSuite(){let hats=0,frequencies=[];let param=()=>({setTargetAtTime:noop,setValueAtTime:noop,cancelScheduledValues:noop,linearRampToValueAtTime:noop,exponentialRampToValueAtTime:(v,t)=>{assert(v>0&&Number.isFinite(t))},value:0});
let unit=()=>({gain:param(),frequency:param(),delayTime:param(),threshold:param(),ratio:param(),attack:param(),release:param(),connect(other){return other},disconnect:noop,start(){assert(this.frequency.value>0);frequencies.push(this.frequency.value)},stop:noop});
env.window.AudioContext=class{currentTime=0;sampleRate=48000;
createBuffer(n,length){return {getChannelData:()=>new Float32Array(length)}}
createBufferSource(){return {...unit(),start(at){assert(this.buffer&&Number.isFinite(at));hats++}}}
destination=unit();createGain=unit;createDynamicsCompressor=unit;createOscillator=unit;createDelay=unit};
let active=new Map,seq=0;
env.setInterval=(fn)=>{active.set(++seq,fn);return seq};env.clearInterval=n=>active.delete(n);
let calls=[];env.setTimeout=(fn,ms)=>{calls.push({id:++seq,fn,at:ctx.window.testTime+ms/1000});return seq};env.clearTimeout=i=>{calls=calls.filter(c=>c.id!==i)};
env.window.testTime=0;
function run(t){for(let i=0;i<t*20;i++){env.window.testTime+=.05;vm.runInContext("ac.currentTime=window.testTime",ctx);for(let fn of active.values())fn();let list=calls.filter(c=>c.at<=env.window.testTime);calls=calls.filter(c=>c.at>env.window.testTime);for(let item of list)item.fn()}}
for(const [,code] of script.matchAll(/<script>\n([\s\S]*?)<\/script>/g))vm.runInContext(code,ctx);
let exec=s=>vm.runInContext(s,ctx);
assert(exec("mount.innerHTML.includes('Las cuerdas al aire')"));
exec("go('lesson',0);linePlay(openStrings())");run(7);assert(!exec('playing'));
assert.equal(frequencies.length,31);
exec("go('score');readId=3;readPlay()");run(14);assert(!exec('playing'));
exec("go('harmony');togglePedal();linePlay(currentScale());");run(10);assert(exec('drone!==null'));exec('cycle()');run(18);assert(!exec("playing"));assert(exec('!drone'));
exec("go('fx');linePlay([33,40,45,null],[],{loop:true})");run(6);assert(exec("playing"));exec("go('ear');begin('interval')");run(3);assert(!exec("playing"));exec('metroToggle()');run(4);exec("silence()");assert(!exec('metID'));

const checks=()=>{
 P=blank();
 for(let strings of [4,5,6]){
  P.strings=strings;assert.equal(quickSet().length,5);
  assert(quickSet().every(q=>q.lid===0||q.lid==null));
  go('lesson',0);trainLesson();assert.equal(targets.length,strings)
 }
 for(let k=0;k<12;k++){
  for(let f=0;f<4;f++)for(let style=0;style<4;style++){
   let bars=bandData(k,f,style);assert.equal(bars.length,f===3?12:4);
   for(let [i,b] of bars.entries()){
    assert.equal(b.line.filter(m=>m!==null).length,[1,2,1,4][style]);
    assert.equal(b.voicing.length,4);
    assert(b.voicing.every(m=>m>=54&&m<=68&&b.ints.includes(pc(m-b.root))));
    assert(b.line.every(m=>m===null||(m>=28&&m<=50&&positions(m))));
    if(style===3)assert.equal(Math.abs(b.line[3]-bars[(i+1)%bars.length].root),1);
    if(style===2)assert([b.ints[1],b.ints[3]].includes(pc(b.line[0]-b.root)))
   }
  }
  for(let l=0;l<3;l++)for(let bars of [2,4,8]){
   let [,line,d]=newReading(k,l,bars);
   assert.equal(line.length,d.length);assert.equal(d.reduce((a,b)=>a+b,0),4*bars);
   for(let m of line)if(m!==null){
    assert(positions(m));const info=paperNote(m,{key:k}),a=info.step+4;
    let written=(Math.floor(a/7)+2)*12+base[mod7(a)]+(info.acc==='♯'?1:info.acc==='♭'?-1:0);
    assert.equal(written,m,info.letter+' / '+k+' / '+m)
   }
   assert.equal(score(line,d,true,true,{key:k}).match(/<svg /g).length,bars/2);
   let part=score(line,d,false,false,{key:k,focus:line.length-1});
   assert.equal(part.match(/<svg /g).length,1);assert(part.includes('data-step="'+(line.length-1)+'"'))
  }
 }
 assert.equal(bandData(0,0,0).map(b=>b.chord).join(' '),'Dm7 G7 Cmaj7 Cmaj7');
 assert.equal(bandData(9,1,3).map(b=>b.chord).join(' '),'Bm7♭5 E7 Am7 Am7');
 assert.equal(bandData(9,1,3)[1].labels[1],'Sol♯');
 assert.equal(bandData(5,3,1).map(b=>b.chord).join(' '),'F7 F7 F7 F7 B♭7 B♭7 F7 F7 C7 B♭7 F7 C7');
 let r=scoreTaps([0,1,2,3],[-.08,1.02,1.5,2.90],1);
 assert.equal(r.score,60);assert.equal(r.extra,1);assert.equal(r.hits.join(','),'-80,20,,-100');
 assert.equal(scoreTaps([0,1,2,3],[],1).score,0);
 assert.equal(scoreTaps([0,1],[.07,1.07],1).bias,70);
 let q=allQ[0],date=new Date(2026,11,30);
 for(let i=0;i<5;i++){let next=new Date(date);next.setDate(next.getDate()+[1,3,7,14,30][i]);remember(q,true,date);assert.equal(P.study[q.id].due,dateKey(next));date=next}
 remember(q,false);assert(dueNow().includes(q));remember(q,true);assert(!dueNow().includes(q));
 go('lesson',2);for(let i=0;i<4;i++)cleanTake();assert.equal(P.daily[dateKey()+'-2'],3);
 go('score');readKey=6;readLevel=2;readRange=8;generateReading();switchDrill();readAnswer('mal');
 while(drill)readAnswer(paperNote(readLine[1][drillStep],{key:readKey}).name);
 assert(drillResult.includes('1 error.'));readInstrument();assert.equal(targets.length,readLine[1].filter(n=>n!=null).length);returnReading();assert.equal(page,'score');
};
exec('('+checks.toString()+')()');
exec("go('combo');P.bpm=120;comboLoop=false");
for(let i=0;i<4;i++){
 exec('formId='+i+';bassStyle='+i+';refresh();playBand()');run(3);assert(exec('!!comboBus'));
 exec("bandLevel('bass',0);assert.equal(comboMix.bass,0);restoreMix()");run(i===3?24:9);
 assert(exec('!playing&&!comboBus'))
}
assert.equal(hats,240);
exec("go('harmony');openCompare();compareD();hearModes()");run(9);assert(exec('!drone&&!playing'));
exec("go('rhythm')");
for(let type=0;type<6;type++){
 exec('beatType='+type+';refresh();startBeat(true)');run(2.5);assert(!exec('playing'));
 exec('startBeat(false);beatRound.got=beatRound.want.slice()');run(11);
 assert(exec('!beatRound && P.taps[0].score===100 && P.taps[0].type==='+type))
}
exec("startBeat(false)");run(2.1);exec("strike();strike();assert.equal(beatRound.got.length,1);silence();assert(!beatRound)");
exec('('+require('./academy-tests.cjs').toString()+')()');
let backupTest=async()=>{
 let before=JSON.stringify(P.lab);await importP({files:[{size:1000,text:async()=>JSON.stringify({pulso:3,data:P})}]});assert(pending);restoreP();assert.equal(JSON.stringify(P.lab),before);
 let candidate=JSON.parse(JSON.stringify(P));candidate.journal=[{text:'Compás 3',day:dateKey(),bpm:60}];
 const loadCopy=async(data,pulso)=>{pending=null;await importP({files:[{size:123,text:async()=>JSON.stringify({data,pulso})}]})};
 candidate.taps=Array.from({length:6},()=>({type:0,bpm:60,day:dateKey(),bias:0,score:100}));await loadCopy(candidate,2);assert(pending);restoreP();assert.equal(P.taps.length,6);assert.equal(P.journal[0].text,'Compás 3');
 for(let k of ['seen','study','taps','daily'])delete candidate[k];
 candidate.done=[0,1,2];await loadCopy(candidate,1);assert(pending);restoreP();assert.equal(P.done.length,3);assert.equal(P.seen.length,3);assert.equal(P.taps.length,0);
 for(let bad of [{bpm:-1},{done:[0,0]},{taps:[{score:140}]},{strings:7},{journal:[{}]}]){
  await loadCopy({...candidate,...bad},1);assert.equal(pending,null);assert.equal(P.done.length,3)
 }
 await loadCopy(candidate,4);assert(!pending)
};
await exec('('+backupTest.toString()+')()');
console.log('PASS portable HTML | 192 band combinations, 108 reading configurations, 6 timing exercises, review scheduling, v1/v2 backups and invalid copies.',frequencies.length,'simulated oscillator starts,',hats,'drum events.');
}
runSuite().catch(e=>{console.error(e);process.exitCode=1});
