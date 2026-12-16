import * as T from 'three'
import { OrbitControls } from './node_modules/three/examples/jsm/controls/OrbitControls.js'

let renderer

// Mesmo layout de src/preview.rs. Agrupa por geometria para desenhar em até três chamadas.
export function decode(buffer, floorIndex) {
  const bytes = new Uint8Array(buffer)
  if (String.fromCharCode(...bytes.slice(0,4)) !== 'CUB1' ||
      buffer.byteLength <= 48 || (buffer.byteLength-48)%52) throw Error('CUB1 inválido')
  const floats = new Float32Array(buffer)
  const vector = offset => new T.Vector3().fromArray(floats, offset)
  const groups = { boxes: [], spheres: [], floor: [] }
  for (let i=48; i<bytes.length; i+=52) {
    const group = i === 48+52*floorIndex ? 'floor' : bytes[i+51] ? 'spheres' : 'boxes'
    groups[group].push(i)
  }
  const scene = new T.Scene()
  const bounds = new T.Box3()
  const material = new T.MeshLambertMaterial({side:T.DoubleSide})
  for (const [name, offsets] of Object.entries(groups)) {
    if (!offsets.length) continue
    const geometry = name === 'spheres' ? new T.SphereGeometry(1,20,14)
      : new T.BoxGeometry().translate(.5,.5,.5)
    geometry.computeBoundingBox()
    const mesh = new T.InstancedMesh(geometry,material,offsets.length)
    mesh.name = name
    const matrix = new T.Matrix4(), color = new T.Color(), box = new T.Box3()
    offsets.forEach((i,index) => {
      for (let column=0;column<4;column++) {
        for (let row=0;row<3;row++) {
          matrix.elements[column*4+row] = floats[i/4+column*3+row]
        }
      }
      mesh.setMatrixAt(index,matrix)
      color.setRGB(bytes[i+48]/255,bytes[i+49]/255,bytes[i+50]/255,T.SRGBColorSpace)
      mesh.setColorAt(index,color)
      if (name !== 'floor') bounds.union(box.copy(geometry.boundingBox).applyMatrix4(matrix))
    })
    scene.add(mesh)
  }
  return {scene,bounds,material,eye:vector(1),target:vector(4),up:vector(7),
    fov:floats[10],aspect:floats[11],count:(bytes.length-48)/52}
}

export async function openScene(canvas,id,floorIndex,signal,framed=false) {
  const kite = framed ? await import('./kite-camera.js') : null
  const response = await fetch('./data/'+id+'.cub',{signal})
  if (!response.ok) throw Error(response.status)
  const buffer = await new Response(response.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer()
  signal.throwIfAborted()
  renderer ??= new T.WebGLRenderer({canvas,antialias:true})
  const {scene,bounds,material,eye,target,up,fov,aspect,count} = decode(buffer,floorIndex)
  const floor = framed ? kite.studio(scene) : scene.getObjectByName('floor')
  const camera = new T.PerspectiveCamera()
  camera.position.copy(eye)
  camera.up.copy(up).normalize()
  const controls = new OrbitControls(camera,canvas)
  // Mantém a direção do render, mas aproxima o pivô da obra.
  if (framed) {
    controls.target.copy(target)
  } else {
    const ray = new T.Ray(eye,target.sub(eye).normalize())
    ray.closestPointToPoint(bounds.getCenter(new T.Vector3()),controls.target)
  }
  const distance = eye.distanceTo(controls.target)
  camera.near = distance/2000
  camera.far = distance*150
  controls.minDistance = distance*.015
  controls.maxDistance = distance*20
  controls.autoRotateSpeed = 1
  controls.update()
  controls.saveState()

  renderer.setClearColor(id === 'binary-kite' ? 0xd5d5d5 : id === 'kite-ss' ? 0xaaaaaa :
    id.startsWith('kite-reflexo') ? 0xf2f2f2 : id.startsWith('kite-') ? 0xc4cad0 : 0xe9e7e1)
  const key = new T.DirectionalLight(framed ? 0xffffff : 0xfff9ef,2.35)
  key.position.set(-4,7,4)
  camera.add(key)
  scene.add(camera,new T.AmbientLight(0xffffff,1.12))
  const panel = framed ? kite.cameraPanel(camera,controls,floor,fov,resize,spin) : null
  canvas.classList.toggle('framed',framed)
  const draw = () => {
    panel?.update()
    renderer.render(scene,camera)
  }
  function resize() {
    const {clientWidth:w,clientHeight:h} = canvas.parentElement
    if (!w || !h) return
    renderer.setPixelRatio(Math.min(devicePixelRatio,1.6))
    const width = framed ? Math.min(w,h*aspect) : w
    const height = framed ? width/aspect : h
    if (framed) {
      canvas.style.width = width+'px'
      canvas.style.height = height+'px'
      panel.place((w-width)/2,(h-height)/2)
    }
    renderer.setSize(width,height,false)
    camera.aspect = width/height
    const half = Math.tan(T.MathUtils.degToRad((panel?.fov ?? fov)/2))
    camera.fov = T.MathUtils.radToDeg(2*Math.atan(half/Math.min(aspect,camera.aspect)))
    camera.updateProjectionMatrix()
    draw()
  }
  const observer = new ResizeObserver(resize)
  observer.observe(canvas.parentElement)
  resize()
  controls.addEventListener('change',draw)
  let last
  function spin(enabled) {
    controls.autoRotate = enabled
    last = performance.now()
    renderer.setAnimationLoop(enabled ? now => {
      controls.update(Math.min(.1,(now-last)/1000))
      last = now
    } : null)
  }
  return {
    count,spin,hasFloor:Boolean(floor),
    reset() { panel?.reset(); controls.reset(); resize() },
    wire(on) { material.wireframe = on; draw() },
    floor(on) { floor.visible = on; draw() },
    dispose() {
      spin(false)
      observer.disconnect()
      panel?.dispose()
      if (framed) {
        floor.dispose()
        canvas.classList.remove('framed')
        canvas.style.width = canvas.style.height = ''
      }
      controls.dispose()
      scene.children.filter(m => m.isInstancedMesh).forEach(m => {
        m.geometry.dispose()
        m.dispose()
      })
      material.dispose()
    }
  }
}
