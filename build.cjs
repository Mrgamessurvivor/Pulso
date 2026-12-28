'use strict';
const fs = require('node:fs');
const vm = require('node:vm');
const assert = require('node:assert/strict');
const { createHash } = require('node:crypto');
const read = name => fs.readFileSync('dist/' + name, 'utf8').replace(/\r\n/g, '\n');
const art = fs.readFileSync('dist/pulso.png').toString('base64');
const html = read('index.html')
  .replace('<link rel="stylesheet" href="styles.css">', () => '<style>' + read('styles.css') + '</style>')
  .replace(/<script src="([^"]+)"><\/script>/g, (_, file) => {
    const source = read(file).replace('src="pulso.png"', () => 'src="data:image/png;base64,' + art + '"');
    new vm.Script(source, { filename: file });
    return '<script>\n' + source + '\n</script>';
  });
assert(html.includes(art));
assert(!html.includes('<script src=') && !html.includes('rel="stylesheet"'));
const sha = createHash('sha256').update(html).digest('hex');
fs.mkdirSync('build', { recursive: true });
fs.writeFileSync('build/Pulso.html', html);
fs.writeFileSync('build/SHA256SUMS.txt', sha + '  Pulso.html\n');
console.log('Pulso.html', sha);

