import {locale,text} from './language.js'
import {prepareJob,tiles} from './render-core.js'

const $ = id => document.getElementById(id)
let compiled

function sizes(base) {
  if (base==='560x644') return [base,'1000x1150','1600x1840','3200x3680']
  const [w,h] = base.split('x').map(Number)
  const gcd = (a,b) => b ? gcd(b,a%b) : a
  const unit = gcd(w,h)
  const x = w/unit, y = h/unit
  return [base,...[1280,1920,3840].map(limit=>{
    const factor = Math.floor(limit/Math.max(x,y))
    return x*factor+'x'+y*factor
  })]
}

export function renderPanel(id,settings,source) {
  const dialog=$('render-dialog'), image=$('render-image'), status=$('render-status')
  const resolution=$('render-size'), start=$('render-start'), cancel=$('render-cancel')
  const progress=$('render-progress'), download=$('render-download'), close=$('render-close')
  const tip=$('render-tip')
  let running, canvas, baseSize

  function stop() {
    if (!running) return
    for (const worker of running.workers) worker.terminate()
    clearInterval(running.clock)
    running = null
    cancel.hidden = tip.hidden = true
  }
  function leave() {
    stop()
    if (dialog.open) dialog.close()
    image.replaceChildren()
    canvas = null
  }
  close.onclick = leave
  dialog.oncancel = event => { event.preventDefault(); leave() }
  cancel.onclick = () => {
    stop()
    status.textContent = text('Canceled. Partial preview.','Cancelado. Prévia parcial.')
  }
  download.onclick = () => {
    const name = id+'-'+canvas.width+'x'+canvas.height+'.png'
    canvas.toBlob(blob=>{
      if (!blob) {
        status.textContent = text('PNG export failed.','Falha ao exportar o PNG.')
        return
      }
      const link = document.createElement('a')
      link.href = URL.createObjectURL(blob)
      link.download = name
      link.click()
      setTimeout(()=>URL.revokeObjectURL(link.href),30000)
    },'image/png')
  }
  resolution.onchange = () => {
    $('command').hidden = true
    $('status').textContent = ''
  }
  start.onclick = async () => {
    const command = settings()
    if (!command || running) return
    const size = resolution.value
    const [width,height] = size.split('x').map(Number)
    const job = {workers:[]}
    running = job
    const began = performance.now()
    const elapsed = () => Math.floor((performance.now()-began)/1000).toLocaleString(locale)+' s'
    const fail = () => {
      if (running !== job) return
      stop()
      status.textContent = text('Render failed. Try a smaller size or a simpler scene.',
        'O render falhou. Tente uma resolução menor ou uma cena mais simples.')
    }
    progress.value = 0
    cancel.hidden = tip.hidden = false
    download.hidden = true
    image.classList.remove('zoom')
    canvas = document.createElement('canvas')
    canvas.width = width
    canvas.height = height
    canvas.setAttribute('aria-label',text('Render. Click for actual size.','Render. Clique para ver em tamanho real.'))
    canvas.tabIndex = 0
    canvas.onclick = () => {
      if (image.classList.toggle('zoom')) {
        image.scrollLeft = (image.scrollWidth-image.clientWidth)/2
        image.scrollTop = (image.scrollHeight-image.clientHeight)/2
      }
    }
    canvas.onkeydown = event => {
      if (event.key==='Enter' || event.key===' ') { event.preventDefault(); canvas.click() }
    }
    image.replaceChildren(canvas)
    $('render-dimensions').textContent = width+' × '+height
    status.textContent = text('Preparing scene…','Preparando cena…')
    dialog.showModal()
    try {
      const ctx = canvas.getContext('2d',{alpha:false})
      ctx.fillStyle = '#e4e3dd'
      ctx.fillRect(0,0,width,height)
      const module = compiled ?? await WebAssembly.compile(await (await fetch('./render.wasm')).arrayBuffer())
      compiled = module
      const {input} = prepareJob(command,await source(),size)
      if (running !== job) return
      const coarse = Math.max(2,Math.ceil(Math.max(width,height)/288))
      const scratch = document.createElement('canvas')
      const preview = scratch.getContext('2d')
      let scale=coarse, queue, remaining, total
      const idle=[]
      function report() {
        const percent = total ? Math.floor(100*(total-remaining)/total) : 0
        progress.value = scale===1 ? percent : 0
        status.textContent = (scale===1 ? text('Rendering ','Renderizando ') : text('First pass ','Prévia '))+
          percent+'% · '+elapsed()
      }
      job.clock = setInterval(report,500)
      function dispatch() {
        while (idle.length && queue.length) idle.pop().postMessage(queue.pop())
      }
      function beginPass(side) {
        queue = tiles(width,height,side,scale)
        remaining = total = queue.length
        report()
      }
      const limit = navigator.deviceMemory <= 4 ? 2 : 4
      const count = Math.min(limit,Math.max(1,(navigator.hardwareConcurrency || 3)-1))
      for (let i=0;i<count;i++) {
        const worker = new Worker(new URL('./render-worker.js',import.meta.url),{type:'module'})
        job.workers.push(worker)
        worker.onerror = fail
        worker.onmessage = ({data}) => {
          if (running !== job) return
          if (data.error) return fail()
          try {
            if (data.side) {
              if (!queue) {
                job.side=data.side
                beginPass(job.side)
              }
            } else {
              const t = data.tile
              const bitmap = new ImageData(data.pixels,t.width,t.height)
              if (scale===1) ctx.putImageData(bitmap,t.x,t.y)
              else {
                scratch.width=t.width
                scratch.height=t.height
                preview.putImageData(bitmap,0,0)
                ctx.drawImage(scratch,t.x*scale,t.y*scale,t.width*scale,t.height*scale)
              }
              remaining--
              if (!remaining) {
                if (scale===1) {
                  stop()
                  progress.value=100
                  download.hidden=false
                  status.textContent = text('Complete','Concluído')+' · '+elapsed()
                  return
                }
                scale=1
                beginPass(job.side)
              }
            }
            idle.push(worker)
            dispatch()
          } catch { fail() }
        }
        worker.postMessage({module,input})
      }
    } catch { fail() }
  }
  return {
    get size() { return resolution.value },
    update(size) {
      if (size===baseSize) return
      const index = Math.max(0,resolution.selectedIndex)
      baseSize = size
      resolution.replaceChildren(...sizes(size).map(value=>new Option(value.replace('x',' × '),value)))
      resolution.selectedIndex = index
    },
    dispose() {
      leave()
      resolution.onchange = dialog.oncancel = close.onclick = start.onclick = download.onclick = cancel.onclick = null
    }
  }
}
