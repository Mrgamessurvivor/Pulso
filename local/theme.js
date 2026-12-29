'use strict';
(() => {
 const root=document.documentElement;
 let mode='light';
 try{if(localStorage.getItem('pulso.theme')==='dark')mode='dark'}catch{}
 root.dataset.theme=mode;
 document.querySelector('meta[name="theme-color"]').content=mode==='dark'?'#1e1e1e':'#fafafc';
})();