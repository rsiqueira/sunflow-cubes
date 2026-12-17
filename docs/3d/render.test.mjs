import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {prepareJob,renderer,tiles,sizes} from './render-core.js'
const module = new WebAssembly.Module(readFileSync(new URL('./render.wasm',import.meta.url)))
const source = readFileSync(new URL('./data/intervalo-sem-piso.es',import.meta.url),'utf8')
const options = " --eye 8.1 -9.5 -5.64 --look 0 0 2 --up 0 0 1 --fov 78 --texture concrete --bg '#828282' --size 560x644 --aa 2"
const interval = 'sunflow render scene.es --sun -66 50 --bounces 1 --light-samples 4'+options
const kite = 'sunflow kite --grid 10 --length 132 --floor -5.95 --linear --ao .5'+options

test('partial tiles cover every output pixel exactly once, center first',()=>{
  for (const scale of [1,4]) {
    const covered = new Uint8Array(Math.ceil(137/scale)*Math.ceil(113/scale))
    const queue = tiles(137,113,32,scale)
    if (scale===1) assert.equal(queue.at(-1).x,64)
    for(const t of queue) {
      for(let y=t.y;y<t.y+t.height;y++) for(let x=t.x;x<t.x+t.width;x++) covered[y*Math.ceil(137/scale)+x]++
    }
    assert(covered.every(v=>v===1))
  }
})

for (const command of [interval,kite]) {
  test(command.split(' ')[1]+' gives the same pixels after a coarse pass and a fresh start',()=>{
    const job=prepareJob(command,source,'65x47')
    const a=renderer(module,job.input), b=renderer(module,job.input)
    const blocks=tiles(job.width,job.height,a.side,1)
    const reference=blocks.map(t=>a.tile(t))
    for (const t of tiles(job.width,job.height,b.side,4)) b.tile(t)
    const pixels=blocks.reverse().map(t=>b.tile(t)).reverse()
    assert.deepEqual(pixels,reference)
    assert(pixels.flatMap(v=>Array.from(v)).some(v=>v<100))
  })
}

test('light samples reduce direct sunlight noise without changing mean brightness',()=>{
  // A uniform plane and black sky isolate the finite solar disc.
  const plane = '{ z -1 s 100 100 1 color #ffffff } box'
  function stats(samples) {
    const command = 'sunflow render scene.es --eye 0 -3 5 --look 0 0 0 --up 0 0 1 --fov 20'+
      ' --sun 0 25 --sun-size 34 --sun-power 2 --sun-color #ffffff --bounces 0'+
      ' --zenith #000000 --horizon #000000 --ground #000000 --aa 1 --light-samples '+samples
    const {input} = prepareJob(command+' --size 32x32',plane,'32x32')
    const wasm = renderer(module,input)
    const pixels = wasm.tile(tiles(32,32,wasm.side,1)[0]).filter((_,i)=>i%4===0)
    const mean = pixels.reduce((a,b)=>a+b,0)/pixels.length
    return {mean, variance:pixels.reduce((sum,v)=>sum+(v-mean)**2,0)/pixels.length}
  }
  const single = stats(1), multi = stats(16)
  assert(single.variance>10)
  assert(multi.variance<single.variance/10)
  assert(Math.abs(single.mean-multi.mean)<6)
})

test('Interval floor toggle reproduces the standalone export and manual script',()=>{
  const bare = 'set background #000000\n{ x -3 z -6 color #ffffee } box\n'
  const exported = bare+'\n{ z -6.75 s 240 240 1 color #cecece } box\r\n'
  const command = 'sunflow render edited.es --eye 4 -5 1 --look 0 0 -5 --up 0 0 1 --fov 65'+
    ' --sun -66 50 --sun-size 34 --light-samples 4 --bounces 1 --aa 2 --size 32x32'
  const pixels = (script,flag='')=>{
    const {input}=prepareJob(command+flag,script,'32x32')
    const wasm=renderer(module,input)
    return wasm.tile(tiles(32,32,wasm.side,1)[0])
  }
  const withFloor=pixels(exported), without=pixels(bare)
  assert.notDeepEqual(withFloor,without)
  for (const script of [bare,exported]) {
    assert.deepEqual(pixels(script,' --interval-floor on'),withFloor)
    assert.deepEqual(pixels(script,' --interval-floor off'),without)
  }
})

test('icon sizes preserve framing and retain the previous resolutions',()=>{
  assert.deepEqual(sizes('560x644'),['220x253','560x644','1000x1150','1600x1840','3200x3680'])
  assert.equal(sizes('640x640')[0],'256x256')
  assert.equal(sizes('768x432')[0],'256x144')
  assert.equal(sizes('432x768')[0],'144x256')
})

test('gallery CUB1 scenes render directly in WebAssembly',()=>{
  for(const name of ['master-sphere','kite-reflexo','kite-frontal']) {
    const data=gunzipSync(readFileSync(new URL('./data/'+name+'.cub',import.meta.url)))
    const {input}=prepareJob('sunflow render '+name+'.cub --size 12x12 --aa 1 --ao .25',Uint8Array.from(data).buffer,'12x12')
    const w=renderer(module,input)
    assert.equal(w.tile(tiles(12,12,w.side,1)[0]).length,12*12*4)
  }
})

test('Studio keeps white concrete distinct from dark blocks inside the Kite',()=>{
  const command = 'sunflow kite --grid 10 --length 132 --seed 70 --cube .89 --white .46'+
    ' --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155'+
    ' --texture concrete --eye 9.55227 9.22995 3.17501 --look 13.59458 8.28285 6.15094'+
    ' --up 0 0 1 --fov 104 --floor -5.95 --size 96x54 --aa 2 --ao .5'
  function sample(flags) {
    const {input}=prepareJob(command+flags,'','96x54')
    const w=renderer(module,input)
    const pixels=new Uint8Array(96*54)
    for (const t of tiles(96,54,w.side,1)) {
      const rgba=w.tile(t)
      for(let i=0;i<t.width*t.height;i++)
        pixels[(t.y+Math.floor(i/t.width))*96+t.x+i%t.width]=rgba[i*4]
    }
    return (x,y)=>pixels[y*96+x]
  }
  const original=sample(" --linear --bg '#f9f9f9'")
  const studio=sample(" --studio --bg '#f2f2f2'")
  assert(original(55,15)<80)
  assert(studio(55,15)>160)
  assert(studio(47,19)>15 && studio(47,19)<85)
  assert.equal(studio(15,13),242)
})

test('fog follows camera depth and preserves empty sky',()=>{
  function pixels(distance,flags) {
    const command='sunflow render fog.es --eye 0 -'+distance+' 0 --look 0 0 0 --up 0 0 1 --fov 58'+
      " --bg '#114488' --size 32x32 --aa 1 "+flags
    const job=prepareJob(command,'{ x -0.5 y -0.5 z -0.5 color #000000 } box','32x32')
    const w=renderer(module,job.input)
    return w.tile(tiles(32,32,w.side,1)[0])
  }
  assert.deepEqual(pixels(3,''),pixels(3,"--fog 0 '#ffffff'"))
  const near=pixels(3,"--fog .2 '#ffffff'"), far=pixels(6,"--fog .2 '#ffffff'")
  const center=4*(16*32+16)
  assert(near[center]>40 && near[center]<70)
  assert(far[center]>150 && far[center]<200)
  assert.deepEqual([...far.slice(0,3)],[17,68,136])
  assert.throws(()=>pixels(3,"--fog -1 '#ffffff'"))
})
