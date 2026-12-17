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
  // Keep the grain attached to each face as the camera moves. Light cubes stay smooth.
  boxes.material.onBeforeCompile = shader => {
    shader.vertexShader = 'varying vec3 blockPoint;\n'+shader.vertexShader.replace(
      '#include <begin_vertex>',
      '#include <begin_vertex>\nblockPoint = (instanceMatrix * vec4(position,1.0)).xyz;')
    shader.fragmentShader = 'varying vec3 blockPoint;\n'+shader.fragmentShader.replace(
      '#include <color_fragment>', `#include <color_fragment>
      if (diffuseColor.r < 0.1) {
        vec3 cell = floor(blockPoint * 12.0);
        float speckle = fract(sin(dot(cell,vec3(12.9898,78.233,37.719))) * 43758.5453);
        float fade = 1.0 - smoothstep(0.04,0.18,length(fwidth(blockPoint)));
        diffuseColor.rgb *= 0.84 + fade * (speckle - 0.5) * 0.86;
      }`)
  }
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
  floor.add(mirror,surface,shadow)
  floor.dispose = () => {
    shadow.material.dispose()
    mirror.dispose()
    surface.geometry.dispose()
    surface.material.dispose()
  }
  floor.userData.floorZ = floorZ
  scene.add(floor)
  return floor
}

export function cameraPanel(camera,controls,floor,initialFov,resize,spin,id,floorZ) {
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
  function setValue(input,value,suffix='') {
    input.max = Math.max(+input.max,Math.ceil(value))
    input.value = value
    const label = pretty.format(value)+suffix
    input.previousElementSibling.textContent = label
    input.setAttribute('aria-valuetext',label)
  }
  function update() {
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
  $('save-view').onclick = () => {
    pause()
    saved = {eye:eye.toArray(),target:target.toArray(),fov:+fov.value,floor:floor.visible}
    $('load-view').disabled = false
    try {
      localStorage.setItem(key,JSON.stringify(saved))
      status.textContent = text('Angle saved in this browser.','Ângulo guardado neste navegador.')
    } catch {
      status.textContent = text('Angle saved for this session.','Ângulo guardado nesta sessão.')
    }
  }
  $('load-view').onclick = () => {
    pause()
    eye.fromArray(saved.eye)
    target.fromArray(saved.target)
    fov.value = saved.fov
    floor.visible = saved.floor
    $('floor').ariaPressed = String(saved.floor)
    controls.update()
    resize()
  }
  $('copy-view').onclick = async () => {
    pause()
    const floorArg = floor.visible ? ' --floor '+floorZ : ''
    const view = '--eye '+vector(eye)+' --look '+vector(target)+' --up 0 0 1 --fov '+fov.value
    if (id === 'intervalo-perspectiva') {
      const source = floor.visible ? 'intervalo-branco' : 'intervalo-sem-piso'
      command.value = 'target/release/sunflow-light render exemplos/novos/'+source+'.es '+view+
        " --bg '#828282' --bg-bottom '#bcbcbc' --sun -66 50 --sun-size 34 --sun-power 2.5"+
        " --zenith '#ffffff' --horizon '#ffffff' --ground '#929292' --sun-color '#ffffff'"+
        ' --exposure .44 --texture .09 32 --bounces 1 --light-samples 16'+
        ' --size 560x644 --aa 3 -o renders/intervalo-angle.png'
    } else {
      command.value = 'target/release/sunflow-light kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 '+
        '--end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 --texture concrete '+
        view+floorArg+" --linear --bg '#f9f9f9' --size 768x432 --aa 3 --ao .5 -o renders/kite-angle.png"
    }
    try {
      await navigator.clipboard.writeText(command.value)
      status.textContent = text('Render command copied.','Comando de renderização copiado.')
    } catch {
      command.hidden = false
      command.focus()
      command.select()
      status.textContent = text('Copy the selected command.','Copie o comando selecionado.')
    }
  }
  controls.addEventListener('start',pause)
  return {
    update,
    place(x,y) {
      info.style.left = (x+8)+'px'
      info.style.top = (y+8)+'px'
    },
    get fov() { return +fov.value },
    reset() { pause(); fov.value = initialFov },
    dispose() {
      controls.removeEventListener('start',pause)
      height.oninput = azimuth.oninput = distance.oninput = fov.oninput = null
      $('save-view').onclick = $('load-view').onclick = $('copy-view').onclick = null
    }
  }
}
