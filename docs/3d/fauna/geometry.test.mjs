import test from 'node:test'
import assert from 'node:assert/strict'
import {hilbert,builders} from './species.js'
import {catalog} from './catalog.js'

test('uma ficha com identificador único e um modelo por espécie',()=>{
  assert.equal(builders.length,12)
  assert.equal(catalog.length,builders.length)
  assert.equal(new Set(catalog.map(x=>x.slug)).size,12)
  for(const item of catalog){
    assert.match(item.slug,/^[a-z-]+$/)
    assert.equal(typeof builders[item.index],'function')
    assert.ok(item.hz>0 && item.depth>0)
  }
})

test('a serpente liga todos os 512 centros por arestas unitárias',()=>{
  const points=Array.from({length:512},(_,i)=>hilbert(i))
  assert.equal(new Set(points.map(p=>p.join(','))).size,512)
  for(const [i,p] of points.entries()){
    assert.ok(p.every(x=>x>=0&&x<8))
    if(i)assert.equal(p.reduce((d,x,k)=>d+Math.abs(x-points[i-1][k]),0),1)
  }
})
