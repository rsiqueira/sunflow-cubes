import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'

const read = file => readFileSync(new URL(file,import.meta.url))
const wasm = new WebAssembly.Module(read('./editor.wasm'))

function compile(source) {
  const w = new WebAssembly.Instance(wasm).exports
  const data = Buffer.from(source)
  const ptr = w.input(data.length)
  new Uint8Array(w.memory.buffer,ptr,data.length).set(data)
  const length = w.compile()
  const result = Buffer.from(w.memory.buffer,w.output(),Math.abs(length))
  if (length < 0) throw Error(result.toString())
  return result
}

test('Apply preserves the vertical axis of both editable gallery scenes',()=>{
  // decode() uses CUB1 camera up (bytes 28–39) to orient every instance.
  for (const [source,scene] of [['stonehenge','stonehenge'],['intervalo-sem-piso','intervalo-perspectiva']]) {
    const edited=compile(read('./data/'+source+'.es'))
    const original=gunzipSync(read('./data/'+scene+'.cub'))
    assert.deepEqual(edited.subarray(28,40),original.subarray(28,40),scene)
  }
})

test('Interval instances match the native CUB1 export without its floor',()=>{
  const source = read('./data/intervalo-sem-piso.es')
  assert.deepEqual(source,read('../../exemplos/novos/intervalo-sem-piso.es'))
  const edited = compile(source)
  assert.equal(edited.subarray(0,4).toString(),'CUB1')
  assert.deepEqual(edited.subarray(48),gunzipSync(read('./data/intervalo-perspectiva.cub')).subarray(48+52))
})

test('edits can mix spheres and boxes and reject invalid rules',()=>{
  assert.equal(compile('box\n{ x 2 } sphere').length,48+2*52)
  assert.throws(()=>compile('unknownRule'))
  assert.throws(()=>compile('line'))
})

test('Stonehenge editor reproduces the 65 stones in the gallery',()=>{
  const edited=compile(read('./data/stonehenge.es'))
  assert.equal(edited.length,48+65*52)
  const native=gunzipSync(read('./data/stonehenge.cub'))
  assert.equal(native.length,edited.length)
  // Native and Wasm trigonometry can round rotated stones differently.
  for (let i=48;i<edited.length;i+=52) {
    for (let j=i;j<i+48;j+=4) assert(Math.abs(edited.readFloatLE(j)-native.readFloatLE(j))<1e-5)
    assert.equal(edited.readUInt32LE(i+48),native.readUInt32LE(i+48))
  }
})
