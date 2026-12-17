import {renderPanel} from './render-panel.js'
import {appearance} from './appearance.js'
import * as T from 'three'
import {locale,text} from './language.js'

const $ = id => document.getElementById(id)
const pretty = new Intl.NumberFormat(locale,{maximumFractionDigits:2})
const precise = new Intl.NumberFormat(locale,{maximumFractionDigits:5,useGrouping:false})
const number = n => String(+n.toFixed(5))
const vector = v => v.toArray().map(number).join(' ')

// Small repeating grain for navigation. Rust samples the actual stone in world space.
export function floorSurface(mesh,instanced) {
  const pixels = new Uint8Array(128*128*4)
  for (let i=0;i<pixels.length;i+=4) {
    const gray = 180+Math.floor(76*T.MathUtils.seededRandom(i+1))
    pixels.set([gray,gray,gray,255],i)
  }
  const grain = new T.DataTexture(pixels,128,128)
  grain.wrapS = grain.wrapT = T.RepeatWrapping
  grain.generateMipmaps = true
  grain.minFilter = T.LinearMipmapLinearFilter
  grain.needsUpdate = true
  let last
  const configure = ({material,width,depth},sunlight) => {
    const key = [material,width,depth,sunlight].join('/')
    if (key===last) return
    last = key
    const stone = material==='sandstone'
    const color = new T.Color(stone ? (sunlight ? 0x928c86 : 0xc9c5c1) : 0xcecece)
    grain.repeat.set(width/6,depth/6)
    mesh.material.map = stone ? grain : null
    mesh.material.needsUpdate = true
    if (instanced) {
      const m = new T.Matrix4().makeScale(width,depth,1)
      m.setPosition(-width/2,-depth/2,mesh.userData.floorZ-1)
      mesh.setMatrixAt(0,m)
      mesh.instanceMatrix.needsUpdate = true
      mesh.setColorAt(0,color)
      mesh.instanceColor.needsUpdate = true
      mesh.computeBoundingSphere()
    } else {
      mesh.material.color.copy(color)
      mesh.scale.set(width/5000,depth/5000,1)
    }
  }
  configure.dispose = () => grain.dispose()
  return configure
}

// Approximate the studio reflection with mirrored instances under a translucent plane.
export function studio(scene,floorZ,reflection) {
  const floor = new T.Group()
  const boxes = scene.getObjectByName('boxes')
  const mirror = reflection ? boxes.clone() : new T.Group()
  mirror.scale.z = -1
  mirror.position.z = 2*floorZ
  const surface = new T.Mesh(new T.PlaneGeometry(5000,5000),
    new T.MeshBasicMaterial({color:0xeaeaea,transparent:true,opacity:.76}))
  surface.position.z = floorZ
  const shadow = new T.Mesh(surface.geometry,new T.ShadowMaterial({opacity:.32,depthWrite:false}))
  shadow.position.z = floorZ
  shadow.renderOrder = 1
  shadow.receiveShadow = true
  const stone = new T.Mesh(surface.geometry,new T.MeshLambertMaterial({color:0xada69e}))
  stone.position.z = floorZ
  stone.receiveShadow = true
  floor.add(mirror,surface,shadow,stone)
  const configure = floorSurface(stone,false)
  floor.configure = (settings,sunlight) => {
    stone.visible = settings.material!=='mirror'
    mirror.visible = surface.visible = shadow.visible = !stone.visible
    if (stone.visible) configure(settings,sunlight)
  }
  floor.configure.dispose = configure.dispose
  floor.dispose = () => {
    stone.material.dispose()
    shadow.material.dispose()
    mirror.dispose?.()
    surface.geometry.dispose()
    surface.material.dispose()
  }
  floor.userData.floorZ = floorZ
  scene.add(floor)
  return floor
}

export function cameraPanel(camera,controls,floor,initialFov,resize,spin,id,floorZ,editor,aspect,buffer,floorIndex) {
  const key = 'sunflow-light.'+id+'.angle'
  const height = $('height'), fov = $('fov'), distance = $('distance')
  const azimuth = $('azimuth')
  const info = $('camera-info'), values = $('camera-values')
  info.open = id === 'kite-reflexo-horizontal'
  const xyz = v => v.toArray().map(n => precise.format(n)).join('  ')
  const coordinates = v => v.toArray().map(n => pretty.format(n)).join(' · ')
  const status = $('status'), command = $('command')
  const eye = camera.position, target = controls.target
  let saved
  try { saved = JSON.parse(localStorage.getItem(key)) } catch {}
  $('load-view').disabled = !saved
  command.hidden = true
  fov.value = initialFov
  const pause = () => {
    spin(false)
    $('spin').ariaPressed = 'false'
    status.textContent = ''
    command.hidden = true
  }
  const style = appearance(id,aspect,()=>{ pause(); resize() })
  function setValue(input,value,suffix='') {
    input.max = Math.max(+input.max,Math.ceil(value))
    input.value = value
    const label = pretty.format(value)+suffix
    input.previousElementSibling.textContent = label
    input.setAttribute('aria-valuetext',label)
  }
  function update() {
    output.update(style.size)
    if (floor.visible && eye.z < floorZ + .05) {
      eye.z = floorZ + .05
      camera.lookAt(target)
    }
    height.min = floor.visible ? .05 : Math.min(-60,Math.floor(eye.z-floorZ))
    setValue(height,eye.z-floorZ)
    setValue(fov,+fov.value,'°')
    const dx = eye.x-target.x, dy = eye.y-target.y
    const radius = Math.hypot(dx,dy)
    setValue(distance,radius)
    setValue(azimuth,T.MathUtils.radToDeg(Math.atan2(dy,dx)),'°')
    $('pitch').textContent = pretty.format(T.MathUtils.radToDeg(Math.atan2(target.z-eye.z,radius)))+'°'
    $('eye-position').textContent = coordinates(eye)
    $('look-position').textContent = coordinates(target)
    values.textContent = [
      style.label,
      text('Height','Altura')+' '+pretty.format(eye.z-floorZ)+' · '+text('Distance','Distância')+' '+pretty.format(radius),
      'FOV '+fov.value+'° · '+text('Floor','Piso')+' '+(floor.visible ? precise.format(floorZ) : text('off','desligado')),
      text('Azimuth','Giro')+' '+azimuth.getAttribute('aria-valuetext')+' · '+text('Pitch','Inclinação')+' '+$('pitch').textContent,
      text('Eye','Câmera')+'  '+xyz(eye),
      text('Target','Alvo')+'  '+xyz(target)
    ].join('\n')
  }
  height.oninput = () => {
    pause()
    eye.z = floorZ + +height.value
    controls.update()
  }
  fov.oninput = () => { pause(); resize() }
  function orbit(az,radius) {
    pause()
    eye.x = target.x + Math.cos(az)*radius
    eye.y = target.y + Math.sin(az)*radius
    controls.update()
  }
  distance.oninput = () => orbit(Math.atan2(eye.y-target.y,eye.x-target.x),+distance.value)
  azimuth.oninput = () => orbit(T.MathUtils.degToRad(+azimuth.value),Math.hypot(eye.x-target.x,eye.y-target.y))
  const view = () => ({eye:eye.toArray(),target:target.toArray(),fov:+fov.value,floor:floor.visible,style:style.save()})
  $('save-view').onclick = () => {
    pause()
    saved = view()
    $('load-view').disabled = false
    try {
      localStorage.setItem(key,JSON.stringify(saved))
      status.textContent = text('Angle saved in this browser.','Ângulo guardado neste navegador.')
    } catch {
      status.textContent = text('Angle saved for this session.','Ângulo guardado nesta sessão.')
    }
  }
  $('load-view').onclick = () => restoreView(saved)
  function restoreView(saved) {
    pause()
    eye.fromArray(saved.eye)
    target.fromArray(saved.target)
    style.restore(saved.style)
    fov.value = saved.fov
    floor.visible = saved.floor
    $('floor').ariaPressed = String(saved.floor)
    controls.update()
    resize()
  }
  function originalFloor() {
    const {material,width,depth} = style.floor
    return id==='intervalo-perspectiva' && floor.visible && material==='matte' && width===240 && depth===240
  }
  function floorArgs() {
    if (!floor.visible) return ''
    const {material,width,depth} = style.floor
    if (material==='mirror') return ' --floor '+floorZ
    const tint = material!=='sandstone' ? '' : style.matchKite ? " --floor-color '#928c86'" :
      style.sunlight ? '' : " --floor-color '#c9c5c1'"
    return ' --floor '+material+':'+number(floorZ)+' --floor-size '+width+' '+depth+tint
  }
  function settings() {
    pause()
    if (editor?.pending) {
      status.textContent = text('Apply your edits first.','Aplique suas mudanças primeiro.')
      return
    }
    const view = '--eye '+vector(eye)+' --look '+vector(target)+' --up 0 0 1 --fov '+fov.value
    const size = ' --size '+output.size+' --aa 3'
    if (id === 'intervalo-perspectiva') {
      const original = originalFloor()
      const source = editor.edited ? 'intervalo-editado.es' :
        'exemplos/novos/'+(original ? 'intervalo-branco' : 'intervalo-sem-piso')+'.es'
      const floorArg = (editor.edited ? ' --interval-floor '+(original ? 'on' : 'off') : '')+(original ? '' : floorArgs())
      return 'target/release/sunflow-light render '+source+floorArg+' '+view+
        style.backgroundArgs+style.lightArgs(original)+style.materialArgs+
        size+' -o renders/intervalo-angle.png'
    } else if (id!=='kite-reflexo-horizontal') {
      const source = id==='stonehenge' ? (editor.edited ? 'stonehenge-editado.es' : 'docs/3d/data/stonehenge.es')
        : 'docs/3d/data/'+id+'.cub'+(floorIndex>=0 ? ' --cub-floor-index '+floorIndex : '')
      const light = style.backgroundArgs+(style.sunlight ? style.lightArgs(false) : ' --studio --ao .75')
      return 'target/release/sunflow-light render '+source+' '+view+light+style.materialArgs+floorArgs()+
        size+' -o renders/'+id+'-angle.png'
    } else {
      // Procedural Kite stores display RGB in AmbOcc. Use linear diffuse
      // albedos for sunlight, as in the CUB1 viewer, before applying concrete.
      const diffuse = style.matchKite && !['grit','shiny'].includes(style.finish)
        ? " --material '#121212=diffuse' --material '#dbdbdb=diffuse'" : ''
      const light = style.sunlight ? style.lightArgs(false)+diffuse : ' --studio --ao .5'
      return 'target/release/sunflow-light kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 '+
        '--end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155'+style.materialArgs+
        ' '+view+floorArgs()+light+style.backgroundArgs+size+' -o renders/kite-angle.png'
    }
  }
  const output = renderPanel(id,settings,()=>editor?.sceneText(originalFloor()) ?? (id==='kite-reflexo-horizontal' ? '' : buffer))
  $('copy-view').onclick = async () => {
    const value = settings()
    if (!value) return
    command.textContent = value
    command.hidden = false
    command.scrollIntoView({block:'nearest'})
    try {
      await navigator.clipboard.writeText(value)
      if (command.hidden || command.textContent!==value) return
      const file = id==='stonehenge' ? 'stonehenge-editado.es' : 'intervalo-editado.es'
      status.textContent = editor?.edited ? text('Command copied. Download '+file+' to the project root.','Comando copiado. Baixe '+file+' na raiz do projeto.') : text('Render command copied.','Comando de renderização copiado.')
    } catch {
      if (command.hidden || command.textContent!==value) return
      command.focus()
      window.getSelection()?.selectAllChildren(command)
      status.textContent = text('Copy the selected command.','Copie o comando selecionado.')
    }
  }
  controls.addEventListener('start',pause)
  return {
    update,style,originalFloor,
    snapshot() {
      if (!settings()) return
      return {...view(),size:output.size,script:editor?.script}
    },
    restore(saved) {
      restoreView(saved)
      $('render-size').value = saved.size
    },
    place(x,y) {
      info.style.left = (x+8)+'px'
      info.style.top = (y+8)+'px'
    },
    get fov() { return +fov.value },
    reset() { pause(); fov.value = initialFov; style.restore() },
    dispose() {
      output.dispose()
      style.dispose()
      controls.removeEventListener('start',pause)
      height.oninput = azimuth.oninput = distance.oninput = fov.oninput = null
      $('save-view').onclick = $('load-view').onclick = $('copy-view').onclick = null
    }
  }
}
