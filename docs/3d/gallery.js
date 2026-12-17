import {library} from './library.js'
import {locale,text} from './language.js'
const landscape = 'kite-reflexo-horizontal'
const interval = 'intervalo-perspectiva'
const hasCamera = id => id === landscape || id === interval
const studioOnly = document.documentElement.hasAttribute('data-studio')
const works = [
  ['master-cube-caos-40',text('Master Cube · Chaos 40','Master Cube · Caos 40'),0],
  ['master-sphere','Master Sphere',1],
  ['spiral-mandala','Spiral Mandala',1],
  ['spiral-forest','Spiral Forest',1],
  ['binary-kite','Binary Kite',-1],
  ['kite-frontal',text('Binary Kite · Front view','Binary Kite · Frontal'),-1],
  ['kite-3x3','Binary Kite · 3×3',-1],
  ['kite-ss','Binary Kite · Structure Synth',-1],
  ['kite-reflexo',text('Binary Kite · Reflection','Binary Kite · Reflexo'),-1],
  [landscape,text('Binary Kite · Landscape reflection','Binary Kite · Reflexo horizontal'),-1],
  [interval,text('Interval in white · Looking up','Intervalo em branco · De baixo para cima'),0]
].filter(([id])=>!studioOnly || hasCamera(id))
const imagePath = id => id === interval ? (studioOnly ? './data/' : '../img/')+id+'.png' : './data/'+id+(id.startsWith('kite-') ? '.png' : '.jpg')
const $ = selector => document.querySelector(selector)
const canvas = $('canvas'), photo = $('#photo'), mode = $('#mode')
const detailKey = 'sunflow-light.detailedPreview'
let quality = 1
try {
  const stored = localStorage.getItem(detailKey)
  quality = stored === 'super' ? 2 : stored === 'false' ? 0 : 1
} catch {}
let current, active, pending
function select(i) {
  pending?.abort()
  active?.dispose()
  active = null
  current = i
  const [id,title] = works[i]
  photo.src = imagePath(id)
  photo.alt = title
  $('h1').textContent = title
  $('#number').textContent = [i+1,works.length].map(n => String(n).padStart(2,'0')).join(' / ')
  $('#status').textContent = ''
  mode.textContent = text('Explore in 3D','Explorar em 3D')
  mode.disabled = photo.hidden = false
  $('#render-actions').hidden = canvas.hidden = $('#controls').hidden = $('#camera').hidden = true
  document.querySelectorAll('nav button').forEach((button,j) => button.ariaCurrent = String(i===j))
}
works.forEach(([id,title],i) => {
  const button = document.createElement('button')
  button.innerHTML = '<img alt="" src="'+imagePath(id)+'">'+title
  button.onclick = () => {
    history.replaceState(null,'','#'+id)
    select(i)
    if (hasCamera(id)) mode.click()
    $('#viewer').scrollIntoView({block:"nearest"})
  }
  $('nav').append(button)
})
const selectHash = () => {
  select(Math.max(0,works.findIndex(([id]) => id === location.hash.slice(1))))
  if (hasCamera(works[current][0])) mode.click()
}
window.addEventListener("hashchange",selectHash)
library(()=>active.snapshot(),scene=>{
  const i = works.findIndex(([id])=>id===scene.id && hasCamera(id))
  if (i<0) return
  if (active?.pending && !confirm(text('Discard unapplied edits?', 'Descartar edições ainda não aplicadas?'))) return
  history.replaceState(null,'','#'+scene.id)
  select(i)
  explore(scene)
  $('#viewer').scrollIntoView({block:'start'})
})
mode.onclick = () => explore()
async function explore(saved) {
  if (active) return select(current)
  mode.disabled = true
  mode.textContent = text('Loading…','Carregando…')
  pending = new AbortController()
  const {signal} = pending
  const [id,,floorIndex] = works[current]
  try {
    const {openScene} = await import('./viewer.js')
    signal.throwIfAborted()
    active = await openScene(canvas,id,floorIndex,signal,hasCamera(id))
    $('#render-actions').hidden = canvas.hidden = $('#controls').hidden = false
    mode.disabled = false
    photo.hidden = true
    mode.textContent = text('View render','Ver fotografia')
    $('#number').textContent += ' · '+active.count.toLocaleString(locale)+text(' objects',' peças')
    $('#floor').hidden = !active.hasFloor
    $('#render-actions').hidden = $('#camera').hidden = $('#shadows').hidden = !hasCamera(id)
    for (const name of ['spin','floor','wire','shadows']) {
      const button = $('#'+name)
      button.ariaPressed = String(name==='floor' || (name==='shadows' && id===interval))
      button.onclick = () => {
        const enabled = button.ariaPressed !== 'true'
        button.ariaPressed = String(enabled)
        if (name==='floor' || name==='spin') {
          $('#command').hidden = true
          $('#status').textContent = ''
        }
        active[name](enabled)
      }
    }
    const buttons = [$('#detail'),$('#super-detail')]
    async function setDetail(level) {
      buttons.forEach((button,i)=>button.ariaPressed = String(level===i+1))
      try {
        await active.detail(level)
      } catch {
        if (signal.aborted || level!==quality) return
        buttons.forEach(button=>button.ariaPressed='false')
        await active.detail(0)
        $('#status').textContent = text('Detailed preview unavailable. Using normal quality.','Prévia detalhada indisponível. Usando qualidade normal.')
      }
    }
    buttons.forEach((button,i)=>{
      button.ariaPressed = 'false'
      button.onclick = () => {
        quality = button.ariaPressed==='true' ? 0 : i+1
        try { localStorage.setItem(detailKey,['false','true','super'][quality]) } catch {}
        return setDetail(quality)
      }
    })
    if (saved) {
      const restored = await active.restore(saved)
      signal.throwIfAborted()
      if (restored) $('h1').textContent = saved.name
      else $('#status').textContent = text('Could not restore the saved script.','Não foi possível restaurar o código salvo.')
    }
    if (quality) await setDetail(quality)
  } catch (error) {
    if (signal.aborted) return
    console.error(error)
    select(current)
    $('#status').textContent = text('Could not load the scene. Check your connection and WebGL 2 support.','Não foi possível abrir a cena. Verifique a conexão e o suporte a WebGL 2.')
  }
}
$('#reset').onclick = () => {
  active.spin(false)
  $('#spin').ariaPressed = 'false'
  active.reset()
}
$('#full').hidden = !document.fullscreenEnabled
$('#full').onclick = () => document.fullscreenElement ? document.exitFullscreen() : $('#viewer').requestFullscreen()

selectHash()
