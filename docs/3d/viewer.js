import {headset} from './vr.js'
import scripts from './data/scripts.js'
import {geometryId,sculptureMaterial} from './appearance.js'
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
  const axis = vector(7)
  const orient = axis.z<0 ? new T.Matrix4().makeScale(1,-1,-1)
    : axis.y===1 && axis.z===0 ? new T.Matrix4().makeRotationX(Math.PI/2) : new T.Matrix4()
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
      matrix.premultiply(orient)
      mesh.setMatrixAt(index,matrix)
      color.setRGB(bytes[i+48]/255,bytes[i+49]/255,bytes[i+50]/255,T.SRGBColorSpace)
      mesh.setColorAt(index,color)
      if (name !== 'floor') bounds.union(box.copy(geometry.boundingBox).applyMatrix4(matrix))
    })
    scene.add(mesh)
  }
  return {scene,bounds,material,eye:vector(1).applyMatrix4(orient),target:vector(4).applyMatrix4(orient),up:vector(7).applyMatrix4(orient),
    fov:floats[10],aspect:floats[11],count:(bytes.length-48)/52}
}

// The Sunflow azimuth is relative to the camera, in the horizontal plane.
function studioLight(scene,interval,bounds,ambient) {
  function cast() {
    for (const obj of scene.children) {
      if (obj.name !== 'boxes' && obj.name !== 'spheres') continue
      obj.castShadow = true
      obj.receiveShadow = true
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
  const baked = scene.getObjectByName('floor')
  if (baked) baked.receiveShadow = true
  const fill = new T.DirectionalLight()
  const bounce = new T.DirectionalLight()
  const up = new T.DirectionalLight()
  up.castShadow = true
  up.shadow.radius = 13
  up.shadow.normalBias = .025
  scene.add(fill,bounce,up,up.target)
  const pixels = new Uint8Array(8)
  const bg = new T.DataTexture(pixels,1,2)
  bg.colorSpace = T.SRGBColorSpace
  bg.minFilter = bg.magFilter = T.LinearFilter
  // Interpolate between texel centers across the full frame, like Rust's backdrop.
  bg.offset.y = .25
  bg.repeat.y = .5
  scene.background = bg
  let lastTop, lastBottom
  function backdrop([top,bottom]) {
    if (top===lastTop && bottom===lastBottom) return
    lastTop = top
    lastBottom = bottom
    for (const [i,color] of [bottom,top].entries()) {
      const rgb = parseInt(color.slice(1),16)
      pixels.set([rgb>>16,(rgb>>8)&255,rgb&255,255],4*i)
    }
    bg.needsUpdate = true
  }

  function fit(next) {
    cast()
    next.getCenter(center)
    radius = Math.max(1,next.getSize(new T.Vector3()).length()*.56)
    for (const light of [sun,up]) {
      light.target.position.copy(center)
      Object.assign(light.shadow.camera,{left:-radius,right:radius,top:radius,bottom:-radius,far:radius*6})
      light.shadow.camera.updateProjectionMatrix()
    }
  }
  fit(bounds)
  return {
    fit,
    update(eye,target,style) {
      backdrop(style.sky)
      const fog = style.fog
      if (fog.density) {
        scene.fog ??= new T.FogExp2(fog.color,fog.density)
        scene.fog.density = fog.density
        scene.fog.color.set(fog.color)
      } else scene.fog = null
      const lights = style.lights()
      const angle = Math.atan2(eye.y-target.y,eye.x-target.x)
      function set(light,spec) {
        light.color.set(spec.color)
        light.intensity = spec.power
        if (spec.az===undefined) return
        const a = angle+T.MathUtils.degToRad(spec.az), el = T.MathUtils.degToRad(spec.el)
        light.position.set(Math.cos(a)*Math.cos(el),Math.sin(a)*Math.cos(el),Math.sin(el))
      }
      set(sun,lights.sun)
      if (!style.sunlight) sun.intensity = 0
      sun.position.multiplyScalar(radius*3).add(center)
      fill.visible = bounce.visible = up.visible = style.sunlight
      if (style.sunlight) {
        set(fill,lights.side)
        set(bounce,lights.lower)
        set(up,lights.top)
        up.position.multiplyScalar(radius*3).add(center)
        set(ambient,lights.ambient)
      } else { ambient.color.set(0xffffff); ambient.intensity=1.12 }
    },
    detail(level) {
      for (const light of scene.children.filter(o=>o.shadow)) {
        const size = Math.min(renderer.capabilities.maxTextureSize,(light === sun ? 1024 : 512)*[.5,1,2,2,4][level])
        const map = light.shadow
        if (map.mapSize.x === size) continue
        map.map?.dispose()
        map.map = null
        map.radius = (light === sun ? (interval ? 5 : 3) : 13)*[.5,1,2.4,2.4,4.8][level]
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

export async function openScene(canvas,id,floorIndex,signal) {
  const interval = id === 'intervalo-perspectiva'
  const henge = id==='stonehenge'
  const editorModule = scripts[id] ? await import('./editor.js') : null
  const kite = await import('./kite-camera.js')
  const response = await fetch('./data/'+geometryId(id)+'.cub',{signal})
  if (!response.ok) throw Error(response.status)
  const buffer = await new Response(response.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer()
  signal.throwIfAborted()
  renderer ??= new T.WebGLRenderer({canvas,antialias:true})
  const {scene,bounds,material,eye,target,up,fov,aspect,count} = decode(buffer,floorIndex)
  const reflection = geometryId(id).startsWith('kite-reflexo')
  const shadows = !reflection || id==='kite-nevoa'
  if (id==='kite-nevoa') eye.set(-9.50813,25.2985,-1.06103)
  const sculpture = sculptureMaterial()
  for (const mesh of scene.children) if (mesh.name!=='floor') mesh.material = sculpture
  const baked = scene.getObjectByName('floor')
  const floorZ = baked ? new T.Box3().setFromObject(baked).max.z :
    henge ? 0 : id==='kite-reflexo' ? -9 : reflection ? -5.95 : bounds.min.z-.1
  const floor = baked ?? kite.studio(scene,floorZ,reflection)
  floor.visible = Boolean(baked || reflection || henge)
  const camera = new T.PerspectiveCamera()
  camera.position.copy(eye)
  camera.up.set(0,0,1)
  const controls = new OrbitControls(camera,canvas)
  controls.rotateSpeed = .6
  controls.panSpeed = .7
  controls.target.copy(target)
  if (!interval && !reflection && !henge) {
    const ray = new T.Ray(eye,target.clone().sub(eye).normalize())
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

  let key
  if (reflection) {
    key = new T.DirectionalLight(0xffffff,2.35)
    key.position.set(-4,7,4)
    camera.add(key)
  }
  const ambient = new T.AmbientLight(0xffffff,interval ? .69 : 1.12)
  scene.add(camera,ambient)
  const studio = studioLight(scene,interval,bounds,ambient)
  studio.enable(shadows)
  if (baked) {
    floor.userData.floorZ = floorZ
    floor.configure = kite.floorSurface(floor, true)
  }
  const editor = editorModule?.sceneEditor(replace,id,()=>panel.originalFloor())
  const panel = kite.cameraPanel(camera,controls,floor,fov,resize,spin,id,floorZ,editor,aspect,buffer,floorIndex)
  function replace(bytes,original) {
    if (bytes.byteLength > 48+110000*52) throw Error()
    const next = original ? decode(buffer,floorIndex) : decode(bytes,-1)
    const oldFloor = next.scene.getObjectByName('floor')
    if (oldFloor) {
      next.scene.remove(oldFloor)
      oldFloor.geometry.dispose()
      oldFloor.dispose()
    }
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
  canvas.classList.add('framed')
  let quality = 1, ao
  const draw = () => {
    if (renderer.xr.isPresenting) return
    panel?.update()
    {
      const style = panel.style
      studio.update(camera.position,controls.target,style)
      sculpture.setFinish(style.finish)
      floor.configure(style.floor,style.sunlight)
      if (reflection) {
        key.intensity = style.sunlight ? 0 : 2.35
      }
    }
    renderer.render(scene,camera)
    if (!sculpture.wireframe) ao?.draw()
  }
  function resize() {
    if (renderer.xr.isPresenting) return
    const frame = panel?.style.aspect ?? aspect
    canvas.classList.toggle('portrait',frame <= 1)
    const {clientWidth:w,clientHeight:h} = canvas.parentElement
    if (!w || !h) return
    const width = Math.min(w,h*frame)
    const height = width/frame
    {
      canvas.style.width = width+'px'
      canvas.style.height = height+'px'
      panel.place((w-width)/2,(h-height)/2)
    }
    // Keep supersampling within a practical GPU budget on large screens.
    const dpr = devicePixelRatio
    const desired = [.8,Math.min(dpr,1.6),Math.min(3,Math.max(1.8,dpr*1.5)),
      Math.min(3.5,Math.max(2.4,dpr*1.75)),Math.min(4,Math.max(3,dpr*2))][quality]
    const budget = [1,2,3.5,4.75,6][quality]*1e6
    const ratio = Math.min(desired,Math.sqrt(budget/(width*height)),
      renderer.capabilities.maxTextureSize/Math.max(width,height))
    renderer.setPixelRatio(ratio)
    renderer.setSize(width,height,false)
    camera.aspect = width/height
    const half = Math.tan(T.MathUtils.degToRad((panel?.fov ?? fov)/2))
    camera.fov = T.MathUtils.radToDeg(2*Math.atan(half/Math.min(frame,camera.aspect)))
    camera.updateProjectionMatrix()
    ao?.resize(canvas.width,canvas.height)
    draw()
  }
  headset(renderer,scene,camera,controls,spin,resize,signal)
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
    count,spin,floorOn:floor.visible,shadowsOn:shadows,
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
      if (level>=2) {
        const {occlusion} = await import('./quality.js')
        if (signal.aborted || level!==quality || ao) return
        ao = occlusion(renderer,scene,camera,[16,24,32][level-2])
      }
      sculpture.detailed?.(level>=2)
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
      {
        studio.dispose()
        sculpture.dispose()
        floor.configure.dispose()
        if (!baked) floor.dispose()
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
