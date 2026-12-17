import {sculptureMaterial} from './appearance.js'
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

// The Sunflow azimuth is relative to the camera, in the horizontal plane.
function studioLight(scene,interval,bounds) {
  function cast() {
    for (const obj of scene.children) {
      if (obj.name !== 'boxes' && obj.name !== 'spheres') continue
      obj.castShadow = true
      obj.receiveShadow = interval
    }
  }
  const sun = new T.DirectionalLight(0xffffff,interval ? 2.15 : 0)
  const center = bounds.getCenter(new T.Vector3())
  let radius
  scene.add(sun,sun.target)
  const shadow = sun.shadow
  shadow.camera.near = .1
  shadow.mapSize.set(1024,1024)
  shadow.normalBias = .024
  shadow.radius = interval ? 5 : 3
  shadow.bias = -.0002
  let fill
  if (interval) {
    scene.getObjectByName('floor').receiveShadow = true
    // Approximate skylight and the bounce from the large pale floor.
    fill = new T.DirectionalLight(0xffffff,1.03)
    const bounce = new T.DirectionalLight(0xffffff,.58)
    bounce.position.set(0,0,-1)
    scene.add(fill,bounce)
    const up = new T.DirectionalLight(0xffffff,1.2)
    up.position.set(0,-.01,24)
    up.castShadow = true
    Object.assign(up.shadow.camera,{left:-8,right:8,bottom:-8,top:8,far:42})
    up.shadow.camera.updateProjectionMatrix()
    up.shadow.radius = 13
    up.shadow.normalBias = .025
    scene.add(up)
    const bg = new T.DataTexture(new Uint8Array([188,188,188,255,130,130,130,255]),1,2)
    bg.colorSpace = T.SRGBColorSpace
    bg.minFilter = bg.magFilter = T.LinearFilter
    bg.needsUpdate = true
    scene.background = bg
  }

  function fit(next) {
    cast()
    next.getCenter(center)
    sun.target.position.copy(center)
    radius = Math.max(1,next.getSize(new T.Vector3()).length()*.56)
    Object.assign(shadow.camera,{left:-radius,right:radius,top:radius,bottom:-radius,far:radius*6})
    shadow.camera.updateProjectionMatrix()
  }
  fit(bounds)
  return {
    fit,
    update(eye,target,style) {
      sun.intensity = style.sunlight ? 2.15 : 0
      const az = T.MathUtils.degToRad(style.az), el = T.MathUtils.degToRad(style.el)
      const angle = Math.atan2(eye.y-target.y,eye.x-target.x)
      fill?.position.set(Math.cos(angle+.64),Math.sin(angle+.64),.15)
      const a = angle+az
      sun.position.set(Math.cos(a)*Math.cos(el),Math.sin(a)*Math.cos(el),Math.sin(el))
        .multiplyScalar(radius*3).add(center)
    },
    detail(level) {
      for (const light of scene.children.filter(o=>o.shadow)) {
        const size = Math.min(renderer.capabilities.maxTextureSize,(light === sun ? 1024 : 512)*2**level)
        const map = light.shadow
        if (map.mapSize.x === size) continue
        map.map?.dispose()
        map.map = null
        map.radius = (light === sun ? (interval ? 5 : 3) : 13)*[1,2.4,4.8][level]
        map.mapSize.set(size,size)
      }
    },
    enable(on) {
      renderer.shadowMap.enabled = sun.castShadow = on
    },
    dispose() {
      renderer.shadowMap.enabled = false
      scene.children.filter(light => light.shadow).forEach(light => light.shadow.dispose())
      scene.background?.dispose()
    }
  }
}

export async function openScene(canvas,id,floorIndex,signal,framed=false) {
  const interval = id === 'intervalo-perspectiva'
  const editorModule = interval ? await import('./editor.js') : null
  const kite = framed ? await import('./kite-camera.js') : null
  const response = await fetch('./data/'+id+'.cub',{signal})
  if (!response.ok) throw Error(response.status)
  const buffer = await new Response(response.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer()
  signal.throwIfAborted()
  renderer ??= new T.WebGLRenderer({canvas,antialias:true})
  const {scene,bounds,material,eye,target,up,fov,aspect,count} = decode(buffer,floorIndex)
  const reflection = framed && !interval
  const sculpture = framed ? sculptureMaterial() : material
  if (framed) scene.getObjectByName('boxes').material = sculpture
  const floor = reflection ? kite.studio(scene) : scene.getObjectByName('floor')
  const camera = new T.PerspectiveCamera()
  camera.position.copy(eye)
  camera.up.copy(up).normalize()
  const controls = new OrbitControls(camera,canvas)
  controls.rotateSpeed = .6
  controls.panSpeed = .7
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
  let key
  if (!interval) {
    key = new T.DirectionalLight(framed ? 0xffffff : 0xfff9ef,2.35)
    key.position.set(-4,7,4)
    camera.add(key)
  }
  scene.add(camera,new T.AmbientLight(0xffffff,interval ? .69 : 1.12))
  const studio = framed ? studioLight(scene,interval,bounds) : null
  studio?.enable(interval)
  const floorZ = interval ? new T.Box3().setFromObject(floor).max.z : floor?.userData.floorZ
  const editor = editorModule?.sceneEditor(replace,floor)
  const panel = framed ? kite.cameraPanel(camera,controls,floor,fov,resize,spin,id,floorZ,editor) : null
  function replace(bytes) {
    if (bytes.byteLength > 48+50000*52) throw Error()
    const next = decode(bytes,-1)
    next.material.dispose()
    if (!Number.isFinite(next.bounds.getSize(new T.Vector3()).length())) throw Error()
    for (const obj of [...scene.children]) {
      if (!obj.isInstancedMesh || obj === floor) continue
      scene.remove(obj)
      obj.geometry.dispose()
      obj.dispose()
    }
    for (const obj of [...next.scene.children]) {
      obj.material = sculpture
      scene.add(obj)
    }
    studio.fit(next.bounds)
    draw()
    return next.count
  }
  canvas.classList.toggle('framed',framed)
  let quality = 0, ao
  const draw = () => {
    panel?.update()
    if (panel) {
      const style = panel.style
      studio.update(camera.position,controls.target,style)
      sculpture.setFinish(style.finish)
      if (reflection) {
        floor.sunlight(style.sunlight)
        key.intensity = style.sunlight ? .65 : 2.35
      }
    }
    renderer.render(scene,camera)
    if (!sculpture.wireframe) ao?.draw()
  }
  function resize() {
    const frame = panel?.style.aspect ?? aspect
    canvas.classList.toggle('portrait',framed && frame <= 1)
    const {clientWidth:w,clientHeight:h} = canvas.parentElement
    if (!w || !h) return
    const width = framed ? Math.min(w,h*frame) : w
    const height = framed ? width/frame : h
    if (framed) {
      canvas.style.width = width+'px'
      canvas.style.height = height+'px'
      panel.place((w-width)/2,(h-height)/2)
    }
    // Keep supersampling within a practical GPU budget on large screens.
    const ratio = quality===2 ? Math.min(4,Math.max(3,devicePixelRatio*2),
      Math.sqrt(6000000/(width*height)),renderer.capabilities.maxTextureSize/Math.max(width,height))
      : quality===1 ? Math.min(3,Math.max(1.8,devicePixelRatio*1.5),
      Math.sqrt(3500000/(width*height))) : Math.min(devicePixelRatio,1.6)
    renderer.setPixelRatio(ratio)
    renderer.setSize(width,height,false)
    camera.aspect = width/height
    const half = Math.tan(T.MathUtils.degToRad((panel?.fov ?? fov)/2))
    camera.fov = T.MathUtils.radToDeg(2*Math.atan(half/Math.min(frame,camera.aspect)))
    camera.updateProjectionMatrix()
    ao?.resize(canvas.width,canvas.height)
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
    get pending() { return editor?.pending },
    snapshot() {
      const view = panel.snapshot()
      if (!view) return
      draw()
      const thumb = document.createElement('canvas')
      const scale = 320/Math.max(canvas.width,canvas.height)
      thumb.width = Math.round(canvas.width*scale)
      thumb.height = Math.round(canvas.height*scale)
      thumb.getContext('2d').drawImage(canvas,0,0,thumb.width,thumb.height)
      return {...view,id,thumbnail:thumb.toDataURL('image/jpeg',.84)}
    },
    async restore(saved) {
      panel.restore(saved)
      if (editor && !await editor.restore(saved.script)) return false
      return true
    },
    reset() { panel?.reset(); controls.reset(); resize() },
    async detail(level) {
      quality = level
      ao?.dispose()
      ao = null
      if (level) {
        const {occlusion} = await import('./quality.js')
        if (signal.aborted || level!==quality || ao) return
        ao = occlusion(renderer,scene,camera,level===2 ? 32 : 16)
      }
      sculpture.detailed?.(level>0)
      if (studio) studio.detail(level)
      resize()
    },
    shadows(on) { studio.enable(on); draw() },
    wire(on) { sculpture.wireframe = on; draw() },
    floor(on) { floor.visible = on; draw() },
    dispose() {
      spin(false)
      observer.disconnect()
      ao?.dispose()
      editor?.dispose()
      panel?.dispose()
      if (framed) {
        studio.dispose()
        sculpture.dispose()
        if (reflection) floor.dispose()
        canvas.classList.remove('framed','portrait')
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
