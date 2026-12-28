import assert from 'node:assert';
import { makeTexture } from './studforge.js';
const size = 64, px = makeTexture({ size, studs: 4, grain: 0 });
assert.equal(px.length, size * size * 4);
// grain off: every stud cell is identical, so the tile repeats seamlessly
for (let y = 0; y < size; y++)
  for (let x = 0; x < size; x++)
    assert.equal(px[(y * size + x) * 4], px[((y % 16) * size + (x % 16)) * 4]);
console.log('ok');
