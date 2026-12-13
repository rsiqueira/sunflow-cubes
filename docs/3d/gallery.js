const works = [
  ['master-cube-caos-40','Master Cube · Caos 40',0],
  ['master-sphere','Master Sphere',1],
  ['spiral-mandala','Spiral Mandala',1],
  ['spiral-forest','Spiral Forest',1],
  ['binary-kite','Binary Kite',-1]
]
const $ = selector => document.querySelector(selector)
const canvas = $('canvas'), photo = $('#photo'), mode = $('#mode')
let current, active, pending
function select(i) {
  pending?.abort()
  active?.dispose()
  active = null
  current = i
  const [id,title] = works[i]
  photo.src = './data/'+id+'.jpg'
  photo.alt = title
  $('h1').textContent = title
  $('#number').textContent = '0'+(i+1)+' / 05'
  $('#status').textContent = ''
  mode.textContent = 'Explorar em 3D'
  mode.disabled = photo.hidden = false
  canvas.hidden = $('#controls').hidden = true
  document.querySelectorAll('nav button').forEach((button,j) => button.ariaCurrent = String(i===j))
}
works.forEach(([id,title],i) => {
  const button = document.createElement('button')
  button.innerHTML = '<img alt="" src="./data/'+id+'.jpg">'+title
  button.onclick = () => select(i)
  $('nav').append(button)
})
select(0)
mode.onclick = async () => {
  if (active) return select(current)
  mode.disabled = true
  mode.textContent = 'Carregando…'
  pending = new AbortController()
  const {signal} = pending
  const [id,,floorIndex] = works[current]
  try {
    const {openScene} = await import('./viewer.js')
    signal.throwIfAborted()
    active = await openScene(canvas,id,floorIndex,signal)
    canvas.hidden = $('#controls').hidden = false
    mode.disabled = false
    photo.hidden = true
    mode.textContent = 'Ver fotografia'
    $('#number').textContent += ' · '+active.count.toLocaleString('pt-BR')+' peças'
    $('#floor').hidden = floorIndex < 0
    for (const name of ['spin','floor','wire']) {
      const button = $('#'+name)
      button.ariaPressed = String(name==='floor')
      button.onclick = () => {
        const enabled = button.ariaPressed !== 'true'
        button.ariaPressed = String(enabled)
        active[name](enabled)
      }
    }
  } catch (error) {
    if (signal.aborted) return
    console.error(error)
    select(current)
    $('#status').textContent = 'Não foi possível abrir a cena. Verifique a conexão e o suporte a WebGL 2.'
  }
}
$('#reset').onclick = () => {
  active.spin(false)
  $('#spin').ariaPressed = 'false'
  active.reset()
}
$('#full').hidden = !document.fullscreenEnabled
$('#full').onclick = () => document.fullscreenElement ? document.exitFullscreen() : $('#viewer').requestFullscreen()
