import {renderPanel} from './render-panel.js'
import {appearance} from './appearance.js'
import * as T from 'three'
import {locale,text} from './language.js'

const floorZ = -5.95
const $ = id => document.getElementById(id)
const pretty = new Intl.NumberFormat(locale,{maximumFractionDigits:2})
const precise = new Intl.NumberFormat(locale,{maximumFractionDigits:5,useGrouping:false})
const number = n => String(+n.toFixed(5))
const vector = v => v.toArray().map(number).join(' ')

// Approximate the studio reflection with mirrored instances under a translucent plane.
export function studio(scene) {
  const floor = new T.Group()
  const boxes = scene.getObjectByName('boxes')
  const mirror = boxes.clone()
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
  floor.sunlight = on => {
    stone.visible = on
    mirror.visible = surface.visible = shadow.visible = !on
  }
  floor.dispose = () => {
    stone.material.dispose()
    shadow.material.dispose()
    mirror.dispose()
    surface.geometry.dispose()
    surface.material.dispose()
  }
  floor.userData.floorZ = floorZ
  scene.add(floor)
  return floor
}

export function cameraPanel(camera,controls,floor,initialFov,resize,spin,id,floorZ,editor) {
  const key = 'sunflow-light.'+id+'.angle'
  const height = $('height'), fov = $('fov'), distance = $('distance')
  const azimuth = $('azimuth')
  const info = $('camera-info'), values = $('camera-values')
  info.open = id !== 'intervalo-perspectiva'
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
  const style = appearance(id === 'intervalo-perspectiva',()=>{ pause(); resize() })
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
  function settings() {
    pause()
    if (editor?.pending) {
      status.textContent = text('Apply your edits first.','Aplique suas mudanças primeiro.')
      return
    }
    const view = '--eye '+vector(eye)+' --look '+vector(target)+' --up 0 0 1 --fov '+fov.value
    const size = ' --size '+output.size+' --aa 3'
    if (id === 'intervalo-perspectiva') {
      const source = editor.edited ? 'intervalo-editado.es' :
        'exemplos/novos/'+(floor.visible ? 'intervalo-branco' : 'intervalo-sem-piso')+'.es'
      const floorArg = editor.edited ? ' --interval-floor '+(floor.visible ? 'on' : 'off') : ''
      return 'target/release/sunflow-light render '+source+floorArg+' '+view+
        " --bg '#828282' --bg-bottom '#bcbcbc'"+style.lightArgs(floor.visible)+style.materialArgs+
        size+' -o renders/intervalo-angle.png'
    } else {
      const floorArg = floor.visible ? ' --floor '+(style.sunlight ? 'sandstone:' : '')+floorZ : ''
      return 'target/release/sunflow-light kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 '+
        '--end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155'+style.materialArgs+
        ' '+view+floorArg+(style.sunlight ? style.lightArgs(floor.visible) : ' --linear')+" --bg '#f9f9f9'"+size+
        ' --ao .5 -o renders/kite-angle.png'
    }
  }
  const output = renderPanel(id,settings,()=>editor?.sceneText() ?? '')
  $('copy-view').onclick = async () => {
    const value = settings()
    if (!value) return
    command.textContent = value
    command.hidden = false
    command.scrollIntoView({block:'nearest'})
    try {
      await navigator.clipboard.writeText(value)
      if (command.hidden || command.textContent!==value) return
      status.textContent = editor?.edited ? text('Command copied. Download intervalo-editado.es to the project root.','Comando copiado. Baixe intervalo-editado.es na raiz do projeto.') : text('Render command copied.','Comando de renderização copiado.')
    } catch {
      if (command.hidden || command.textContent!==value) return
      command.focus()
      window.getSelection()?.selectAllChildren(command)
      status.textContent = text('Copy the selected command.','Copie o comando selecionado.')
    }
  }
  controls.addEventListener('start',pause)
  return {
    update,style,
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
