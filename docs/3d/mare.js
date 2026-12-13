import {text} from './language.js'
import * as T from 'three'
import {OrbitControls} from './node_modules/three/examples/jsm/controls/OrbitControls.js'
import {oceanSound} from './mare-sound.js'
import {decode} from './viewer.js'

// A ordem de geração em kite.rs é fita por fita, da base para a ponta.
// Integra os elos já rotacionados para manter os comprimentos em toda a curva.
function swimmer(mesh, length=132, grid=10) {
  if (mesh.count !== grid*grid*length) throw Error('Geometria inesperada')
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
      const phase = time*1.65 - s*8 + .24*(strand%grid) + .16*Math.floor(strand/grid)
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

// Reamostra a trajetória em vez de separar os cubos. Cada elo novo avança
// pela largura local da fita. A grade do filhote continua tendo cem fitas.
function variant(original, grid, length) {
  const mesh = new T.InstancedMesh(original.geometry,original.material,grid*grid*length)
  const m = new T.Matrix4(), c = new T.Color(), center = new T.Vector3()
  const half = new T.Vector3(.5,.5,.5), prev = new T.Vector3(), delta = new T.Vector3()
  for (let i=0;i<grid*grid;i++) {
    const strand = Math.floor(i/grid)*10+i%grid
    for (let j=0;j<length;j++) {
      const k = Math.round(j*131/(length-1))
      const index = strand*132+k
      original.getMatrixAt(index,m)
      if (!j) center.copy(half).applyMatrix4(m)
      else {
        original.getMatrixAt(index-1,m)
        prev.copy(half).applyMatrix4(m)
        original.getMatrixAt(index,m)
        center.add(delta.copy(half).applyMatrix4(m).sub(prev))
      }
      mesh.setMatrixAt(i*length+j,m.setPosition(center).multiply(translation))
      original.getColorAt(strand*132+(j*53)%132,c)
      mesh.setColorAt(i*length+j,c)
    }
  }
  return mesh
}

// Uma textura pequena para toda a água. As faixas têm bordas difusas e
// convergem acima da superfície. Só repintamos quando muda a profundidade.
function ocean(scene, top, rim) {
  const water = document.createElement('canvas')
  water.width=water.height=512
  const ctx = water.getContext('2d')
  const texture = scene.background = new T.CanvasTexture(water)
  texture.colorSpace = T.SRGBColorSpace
  texture.repeat.set(.92,1)
  scene.fog = new T.Fog(0x062639,36,128)
  const deep=new T.Color(0x010818), shallow=new T.Color(0x168f9d)
  return light=>{
    const gradient=ctx.createRadialGradient(322,-95,6,322,-95,645)
    const tint = (a,b) => '#'+new T.Color(a).lerp(new T.Color(b),light**2).getHexString()
    gradient.addColorStop(0,tint(0x08213e,0x7fe8e7))
    gradient.addColorStop(.54,tint(0x021027,0x08778a))
    gradient.addColorStop(1,tint(0x010411,0x02304c))
    ctx.fillStyle=gradient
    ctx.fillRect(0,0,512,512)
    ctx.save()
    ctx.globalCompositeOperation='lighter'
    for (const [x,width,strength] of [[100,66,.07],[159,13,.045],[219,38,.10],[261,9,.055],[308,59,.13],[341,16,.07],[416,25,.04]]) {
      ctx.save()
      ctx.translate(x,0)
      ctx.rotate(Math.atan((316-x)/260))
      const beam=ctx.createLinearGradient(-width,0,width,0)
      for (const t of [0,.25,.5,.75,1]) beam.addColorStop(t,'rgba(145,233,244,'+Math.sin(t*Math.PI)**2*strength*light+')')
      ctx.fillStyle=beam
      ctx.fillRect(-width,-200,2*width,1000)
      ctx.restore()
    }
    ctx.restore()
    const shade=ctx.createLinearGradient(0,0,0,512)
    shade.addColorStop(0,'#00081700')
    shade.addColorStop(1,'#000819a0')
    ctx.fillStyle=shade
    ctx.fillRect(0,0,512,512)
    texture.needsUpdate=true
    scene.fog.color.copy(deep).lerp(shallow,light**2)
    top.intensity=.85+4.5*light
    rim.intensity=1+1.9*light
  }
}

async function start(root) {
  const status = root.querySelector('[role=status]')
  const button = root.querySelector('footer button')
  const res = await fetch('./data/kite-reflexo.cub')
  if (!res.ok) throw Error(res.status)
  const {scene} = decode(await new Response(res.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer(),-1)
  const original = scene.getObjectByName('boxes')
  original.material.side = T.FrontSide
  const move = swimmer(original)
  const solo = !root.querySelector('.dive select')
  const mode = root.querySelector('.dive select')
  const depth = root.querySelector('input')
  const sound = root.querySelector('[data-sound]')
  let audio, audible=false, light=.58, family
  const template = solo ? null : original.clone()
  function school() {
    const long = variant(template,10,218)
    const small = variant(template,5,72)
    const baby = template
    const drift = swimmer(long,218), dart = swimmer(small,72,5), follow = swimmer(baby)
    baby.scale.setScalar(.34)
    small.scale.setScalar(.82)
    scene.add(long,small,baby)
    let lastPose=-1
    return (t,group,force)=>{
      long.visible=true
      long.scale.setScalar(group?1.16:1)
      small.visible=baby.visible=group
      if (force || t-lastPose>=1/30-.001) {
        drift(.72*t+1.4)
        if(group) {
          follow(1.28*t+2)
          dart(1.1*t+5)
        }
        lastPose=t
      }
      if (!group) {
        long.position.set(0,0,Math.sin(t*.48))
        long.rotation.y += .23
        return
      }
      long.position.set(15+9*Math.sin(.19*t),-20,25+3*Math.cos(.34*t))
      long.rotation.y=.35+.07*Math.cos(.29*t)
      long.rotation.z=.12*Math.sin(.35*t)
      small.position.set(-22+7*Math.sin(.38*t),-6,5+4*Math.sin(.54*t))
      small.rotation.z=.28*Math.cos(.38*t)
      const approach=Math.cos(.39*t)
      baby.position.set(9*Math.sin(.39*t),12+6*approach,-6+2*Math.cos(.78*t))
      baby.rotation.z=.22*Math.sin(.39*t)
      baby.rotation.y=.14*Math.cos(.78*t)
    }
  }
  const canvas = root.querySelector('canvas')
  const renderer = new T.WebGLRenderer({canvas,antialias:true})
  const camera = new T.PerspectiveCamera(43,1,.2,350)
  camera.up.set(0,0,1)
  const controls = new OrbitControls(camera,canvas)
  controls.target.set(17,6,10)
  controls.minDistance = 12
  controls.maxDistance = 125
  const dir = new T.Vector3(-.63,1,.24).normalize()
  function frameView() {
    const group = mode?.value==='school', long = mode?.value==='long'
    controls.target.set(long?27:group?21:17,6,group?14:10)
    const dist = (group?134:long?109:68)/Math.min(1,camera.aspect*.93)
    controls.maxDistance=dist*2
    camera.far=dist*2+180
    camera.position.copy(controls.target).addScaledVector(dir,dist)
    camera.updateProjectionMatrix()
    controls.update()
  }
  function resize() {
    const {clientWidth:w,clientHeight:h}=canvas
    if (!w || !h) return
    camera.aspect = w/h
    renderer.setPixelRatio(Math.min(devicePixelRatio,w<680?1:1.5))
    renderer.setSize(w,h,false)
    frameView()
  }
  const top = new T.DirectionalLight(0xc3f8ff,3.5)
  top.position.set(-15,8,40)
  const rim = new T.DirectionalLight(0x27c6e7,2.1)
  rim.position.set(30,-15,8)
  scene.add(top,rim,new T.AmbientLight(0x9bbde9,.85))

  const illuminate=ocean(scene,top,rim)
  illuminate(light)
  resize()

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
    scene.background.offset.x=.04+.026*Math.sin(time*.24)+.012*Math.sin(controls.getAzimuthalAngle())
    renderer.render(scene,camera)
  }
  let time=0, last=0, playing=false, visible=true
  function pose(force=false) {
    const group=mode?.value==='school'
    original.visible=mode?.value!=='long'
    if (original.visible) move(time)
    if (!solo && (group || !original.visible)) {
      family ??= school()
      family(time,group,force)
    } else if (family) {
      for(const mesh of scene.children) if(mesh.isInstancedMesh && mesh!==original) mesh.visible=false
    }
    if (audible) audio.update(light,group && Math.cos(.39*time)>.72,-.55*Math.sin(.39*time))
  }
  function frame(now) {
    if ((canvas.clientWidth<680 || mode?.value==='school') && now-last<32) return
    const dt = Math.max(0,Math.min(.08,(now-last)/1000))
    time += dt
    last = now
    pose()
    for (let i=0;i<points.length;i+=3) {
      points[i] += dt*4
      if (points[i]>70) points[i]-=140
    }
    dust.attributes.position.needsUpdate=true
    draw()
  }
  function play(value) {
    playing=value
    button.textContent=value?text('Pause','Pausar'):text('Play','Animar')
    last=performance.now()
    const active=value && visible && !document.hidden
    renderer.setAnimationLoop(active?frame:null)
    audio?.enable(active && audible)
  }
  controls.addEventListener('change',()=>{if(!playing) draw()})
  new ResizeObserver(()=>{resize();draw()}).observe(canvas)
  new IntersectionObserver(([entry])=>{
    visible=entry.isIntersecting
    play(playing)
  }).observe(canvas)
  document.addEventListener('visibilitychange',()=>play(playing))
  if (!solo) {
    mode.onchange=()=>{pose(true);frameView();draw()}
    depth.oninput=()=>{
      light=1-depth.valueAsNumber/100
      illuminate(light)
      draw()
    }
    sound.onclick=()=>{
      try {
        audio ??= oceanSound()
        audible=!audible
        sound.setAttribute('aria-pressed',String(audible))
        sound.textContent=audible?text('Sound on','Som ligado'):text('Enable sound','Ligar som')
        play(playing || audible)
        pose(true)
      } catch {
        status.textContent=text('Audio is unavailable in this browser.','Áudio indisponível neste navegador.')
      }
    }
    mode.disabled=depth.disabled=sound.disabled=false
  }
  button.onclick=()=>play(!playing)
  button.disabled=false
  status.textContent=text('Drag to orbit · Scroll or pinch to zoom','Arraste para girar · Roda ou pinça para zoom')
  pose(true)
  draw()
  play(!matchMedia('(prefers-reduced-motion: reduce)').matches)
}
function mount(root) {
  start(root).catch(e=>{
    console.error(e)
    root.querySelector('[role=status]').textContent=text('Could not open the WebGL 2 scene.','Não foi possível abrir a cena em WebGL 2.')
  })
}

mount(document.querySelector('main.mare'))
