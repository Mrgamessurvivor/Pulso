const fs=require('node:fs'),assert=require('node:assert/strict'),vm=require('node:vm');
const elements={},saved={};let actions=0,views=0;
const noop=()=>{};
function inspect(s){
 views++;assert(!/\b(undefined|NaN)\b/.test(s),'missing data '+s.match(/.{0,90}(undefined|NaN).{0,90}/g));
 for(const match of s.matchAll(/ on(?:click|change|input|keydown|pointerdown)="([^"]*)"/g)){
  actions++;
  try{new Function(match[1])}catch(e){throw new Error(match[1]+' '+e.message)}
 }
}
const node=()=>({style:{},classList:{contains:()=>false,remove:noop,toggle:noop,add:noop},addEventListener:noop,showModal:noop,close:noop,
 get innerHTML(){return this.html||''},set innerHTML(t){this.html=t;inspect(t)}});
let env={console,assert,performance:{now:()=>12345},window:{addEventListener:noop,scrollTo:noop},localStorage:{getItem:k=>saved[k],setItem:(k,v)=>saved[k]=v},
 document:{body:node(),addEventListener:noop,querySelector:s=>elements[s]??=node(),querySelectorAll:()=>[]},setTimeout:noop,clearTimeout:noop,setInterval:noop,clearInterval:noop};
let ctx=vm.createContext(env);
module.exports={env,ctx,elements,saved,noop};
if (require.main===module){
let index=fs.readFileSync('dist/index.html','utf8');
for(const [,name] of index.matchAll(/script src="(.*?)"/g))vm.runInContext(fs.readFileSync('dist/'+name,'utf8'),ctx,{filename:name});
let suite=()=>{
assert.equal(course.length,24);
for(let sr of [44100,48000,96000]){
 let samples=new Float32Array(sr>64000?16384:8192);assert.equal(detectBass(samples,sr),null);
 for(let m=23;m<=59;m++)for(let shift of [0,-23,19]){
 let hz=440*2**((m-69+shift/100)/12);
 for(let i=0;i<samples.length;i++){let a=2*Math.PI*hz*i/sr;samples[i]=.18*Math.sin(a)+.07*Math.sin(2*a)+.035*Math.sin(3*a)}
 let out=detectBass(samples,sr);assert(out);assert.equal(out.m,m);assert(Math.abs(out.cents-shift)<=2,"pitch cents "+out.cents+" / "+shift)
 }
} console.log("333 simulated tuner tests passed");assert.equal(allQ.length,48);
assert.equal(staffStep(28),-2);assert.equal(staffStep(41),6);assert.equal(staffStep(45),8);assert.equal(staffStep(36),3);
assert.equal(chordData(0,'Mayor').map(v=>v.name).join(' '),'Cmaj7 Dm7 Em7 Fmaj7 G7 Am7 Bm7♭5');
assert.equal(spelled(4,'Frigio').join(' '),'Mi Fa Sol La Si Do Re');
assert.equal(spelled(2,'Dórico').join(' '),'Re Mi Fa Sol La Si Do');
for(let lang of [true,false]){
 P.letters=lang;
 for(let k=0;k<12;k++)for(let m=0;m<8;m++)for(let n of [3,4]){
  key=k;mode=m;size=n;
  const notes=spelled(k,modeNames[m],true);assert.equal(new Set(notes).size,7);
  notes.forEach((s,i)=>assert.equal(pc(base[abc.indexOf(s[0])]+(s.endsWith('♭')?-1:1)*(s.length-1)),pc(k+scales[modeNames[m]][i])));
  for(let c of chordData(k,modeNames[m],n)){assert.equal(c.m.length,n);assert(c.ints.every(x=>Number.isInteger(x)))}
  go('harmony')
 }
 for(let s of [4,5,6]){
  P.strings=s;
  for(let p of ['home','route','quiz','progress','neck','score','harmony','fx','ear','tuner','combo','rhythm','help'])go(p);
  for(let i=0;i<readings.length;i++){readId=i;go('score')}
  for(let i=0;i<24;i++){
   let l=course[i];go('lesson',i);trainLesson();go('lesson',i);openTool();assert(l.line.every(n=>n===null||!!positions(n)));
   if(i>=4)assert.equal((l.dur.length?l.dur.reduce((a,b)=>a+b,0):l.line.length)%4,0);
   begin('lesson',i);answer(0);advance();answer(1);advance();
  }
 }
 for(let t of ['dir','read','fret','keys','triad','interval','degree','quality'])for(let i=0;i<200;i++){
  let q=makeQ(t);assert.equal(q.choices.length,new Set(q.choices).size);assert(q.choices.length>=3);assert(q.choices.every(x=>x&&typeof x==='string'))
 }
}
P=blank();
for(let i=0;i<24;i++){
 begin('lesson',i);for(let j of [0,1]){answer(nowQuiz.choices.indexOf(nowQuiz.list[j].choices[0]));advance()}
 assert(P.done.includes(i));assert.equal(P.mistakes.length,0)
}
assert.equal(percent(),100);go('home');go('progress');settings();metronome();volumeBox();
begin('quick');assert.equal(nowQuiz.list.length,5);
for(let j=0;j<5;j++){answer(nowQuiz.choices.indexOf(nowQuiz.list[j].choices[1]));advance()}
assert.equal(P.mistakes.length,5);
begin('review');for(let j=0;j<5;j++){answer(nowQuiz.choices.indexOf(nowQuiz.list[j].choices[0]));advance()}
assert.equal(P.mistakes.length,0);
assert.equal(JSON.parse(localStorage.getItem(storage)).done.length,24);
};
vm.runInContext('('+suite.toString()+')()',ctx);
console.log('PASS',views,'rendered sections',actions,'event handlers | 24 lessons, 48 questions, 12 keys, 8 scales, 4/5/6 strings, quizzes, progress and review');


}
