import * as T from 'three'
import {OrbitControls} from './node_modules/three/examples/jsm/controls/OrbitControls.js'
import {decode} from './viewer.js'

const status = document.querySelector('[role=status]')
const button = document.querySelector('button')

// A ordem de geração em kite.rs é fita por fita, da base para a ponta.
// Integra os elos já rotacionados para manter os comprimentos em toda a curva.
function swimmer(mesh) {
  const length = 132
  if (mesh.count !== 100*length) throw Error('Geometria inesperada')
  const sources = []
  const half = new T.Vector3(.5,.5,.5)
  let previous
  for (let i=0;i<mesh.count;i++) {
    const matrix = new T.Matrix4()
    mesh.getMatrixAt(i,matrix)
    const center = half.clone().applyMatrix4(matrix)
    const step = i%length ? center.clone().sub(previous) : center
    sources.push({step,matrix})
    previous = center
  }
  mesh.instanceMatrix.setUsage(T.DynamicDrawUsage)
  mesh.frustumCulled = false
  const rot = new T.Matrix4(), m = new T.Matrix4(), euler = new T.Euler()
  const center = new T.Vector3(), delta = new T.Vector3()
  return time => {
    for (let i=0;i<mesh.count;i++) {
      const {step,matrix} = sources[i]
      const j = i%length, strand = Math.floor(i/length)
      const s = j/(length-1)
      const phase = time*1.65 - s*8 + .24*(strand%10) + .16*Math.floor(strand/10)
      const amp = .58 * Math.min(1, s*3)**2
      rot.makeRotationFromEuler(euler.set(0,amp*Math.sin(phase),amp*.78*Math.cos(phase+time*.35)))
      if (!j) center.copy(step)
      else center.add(delta.copy(step).applyMatrix4(rot))
      m.multiplyMatrices(rot,matrix).setPosition(center)
      m.multiply(translation)
      mesh.setMatrixAt(i,m)
    }
    mesh.instanceMatrix.needsUpdate = true
    mesh.position.set(0,Math.sin(time*.48)*1.4,Math.sin(time*.83)*1.2)
    mesh.rotation.set(.09*Math.sin(time*.5),.075*Math.cos(time*.83),.08*Math.sin(time*.48))
  }
}
const translation = new T.Matrix4().makeTranslation(-.5,-.5,-.5)

async function start() {
  const res = await fetch('./data/kite-reflexo.cub')
  if (!res.ok) throw Error(res.status)
  const {scene} = decode(await new Response(res.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer(),-1)
  const move = swimmer(scene.getObjectByName('boxes'))
  const canvas = document.querySelector('canvas')
  const renderer = new T.WebGLRenderer({canvas,antialias:true})
  const camera = new T.PerspectiveCamera(43,1,.2,350)
  camera.up.set(0,0,1)
  const controls = new OrbitControls(camera,canvas)
  controls.target.set(17,6,10)
  controls.minDistance = 12
  controls.maxDistance = 125
  const dir = new T.Vector3(-.63,1,.24).normalize()
  function resize() {
    camera.aspect = innerWidth/innerHeight
    const dist = 68/Math.min(1,camera.aspect*0.93)
    controls.maxDistance = dist*2
    camera.position.copy(controls.target).addScaledVector(dir,dist)
    camera.updateProjectionMatrix()
    renderer.setPixelRatio(Math.min(devicePixelRatio,1.5))
    renderer.setSize(innerWidth,innerHeight,false)
    controls.update()
  }
  const water = document.createElement('canvas')
  water.width = water.height = 512
  const ctx = water.getContext('2d')
  const glow = ctx.createRadialGradient(335,-65,10,335,-65,580)
  glow.addColorStop(0,'#22687a')
  glow.addColorStop(.55,'#073044')
  glow.addColorStop(1,'#021421')
  ctx.fillStyle = glow
  ctx.fillRect(0,0,512,512)
  scene.background = new T.CanvasTexture(water)
  scene.background.colorSpace = T.SRGBColorSpace
  scene.fog = new T.Fog(0x062639,36,128)
  resize()
  addEventListener('resize',resize)
  const top = new T.DirectionalLight(0xc3f8ff,3.5)
  top.position.set(-15,8,40)
  const rim = new T.DirectionalLight(0x27c6e7,2.1)
  rim.position.set(30,-15,8)
  scene.add(top,rim,new T.AmbientLight(0x9bbde9,.85))

  // O deslocamento das partículas em relação à câmera sugere o avanço na água.
  const dust = new T.BufferGeometry()
  const points = new Float32Array(2400*3)
  for (let i=0;i<points.length;i++) points[i]=Math.random()*140-70
  dust.setAttribute('position',new T.BufferAttribute(points,3))
  const plankton = new T.Points(dust,new T.PointsMaterial({
    color:0x97eaff,size:.105,transparent:true,opacity:.52,depthWrite:false
  }))
  scene.add(plankton)
  function draw() {
    const distance = camera.position.distanceTo(controls.target)
    scene.fog.near = Math.max(0,distance-29)
    scene.fog.far = distance+63
    renderer.render(scene,camera)
  }
  let time=0, last=0, playing=false
  function frame(now) {
    const dt = Math.max(0,Math.min(.08,(now-last)/1000))
    time += dt
    last = now
    move(time)
    for (let i=0;i<points.length;i+=3) {
      points[i] += dt*4
      if (points[i]>70) points[i]-=140
    }
    dust.attributes.position.needsUpdate=true
    draw()
  }
  function play(value) {
    playing=value
    button.textContent=value?'Pausar':'Animar'
    last=performance.now()
    renderer.setAnimationLoop(value?frame:null)
  }
  controls.addEventListener('change',()=>{if(!playing) draw()})
  addEventListener('resize',()=>{if(!playing) draw()})
  button.onclick=()=>play(!playing)
  button.disabled=false
  status.textContent='Arraste para girar · Roda ou pinça para zoom'
  move(0)
  draw()
  play(!matchMedia('(prefers-reduced-motion: reduce)').matches)
}
start().catch(e=>{console.error(e);status.textContent='Não foi possível abrir a cena em WebGL 2.'})
