import scripts from './data/scripts.js'
import {text,locale} from './language.js'

const $ = id => document.getElementById(id)
const floorCode = '\n{ z -6.75 s 240 240 1 color #cecece } box\n'
const drafts = new Map()

function diagnostic(message) {
  if (locale === 'pt-BR') return message
  const [kind,...rest] = message.split(': ')
  const label = {
    'regra desconhecida':'Unknown rule',
    'transformação desconhecida':'Unknown transformation',
    'símbolo inválido':'Invalid symbol',
    'fração inválida':'Invalid fraction',
    'nome de configuração inválido':'Invalid setting'
  }[kind]
  if (label) return label+': '+rest.join(': ')
  const token = message.split('achei ')[1]
  return token ? 'Unexpected token: '+token : ''
}

export function sceneEditor(replace,id,originalFloor) {
  const file = scripts[id]
  const seed = id==='kite-ss' || id==='binary-kite' ? 2 : 1
  const filename = (id==='intervalo-perspectiva' ? 'intervalo' : id)+'-editado.es'
  let draft = drafts.get(id)
  const toggle = $('edit-scene'), panel = $('editor'), source = $('source')
  const feedback = $('feedback'), apply = $('apply')
  let original, applied, worker, timer
  const abort = new AbortController()
  toggle.hidden = false
  const stop = () => {
    clearTimeout(timer)
    worker?.terminate()
    worker = null
    apply.disabled = false
  }
  const dirty = () => {
    draft = source.value
    drafts.set(id,draft)
    feedback.textContent = draft === applied ? '' : text('Apply to update the preview.','Aplique para atualizar a prévia.')
  }
  toggle.onclick = async () => {
    panel.hidden = !panel.hidden
    toggle.setAttribute('aria-expanded',String(!panel.hidden))
    if (panel.hidden) return
    await load()
    source.focus({preventScroll:true})
  }
  async function load() {
    if (!original) {
      source.disabled = apply.disabled = $('original').disabled = $('download').disabled = true
      try {
        const res = await fetch('./data/'+file,{signal:abort.signal})
        if (!res.ok) throw Error()
        original = applied = await res.text()
        source.value = draft ?? original
        dirty()
        source.disabled = apply.disabled = $('original').disabled = $('download').disabled = false
      } catch {
        feedback.textContent = text('Could not open the scene.','Não foi possível abrir a cena.')
      }
    }
  }
  source.oninput = dirty
  $('original').onclick = () => { source.value = original; dirty() }
  apply.onclick = () => build()
  function build(done = ()=>{}) {
    const script = source.value
    if (script===applied) {
      feedback.textContent = text('Preview is up to date.','A prévia está atualizada.')
      done(true)
      return
    }
    const data = new TextEncoder().encode(script)
    if (data.length > 262144) {
      done(false)
      feedback.textContent = text('Source exceeds 256 KiB.','O código ultrapassa 256 KiB.')
      return
    }
    apply.disabled = true
    feedback.textContent = text('Building…','Gerando…')
    const fail = error => {
      done(false)
      stop()
      const reason = {
        count:text('Use up to 50,000 objects and 110,000 visible parts.','Use até 50 mil objetos e 110 mil peças visíveis.'),
        shape:text('Use box, sphere or grid.','Use box, sphere ou grid.'),
        load:text('Could not load the editor.','Não foi possível carregar o editor.'),
        limit:text('Time or memory limit reached.','Limite de tempo ou memória atingido.')
      }[error]
      feedback.textContent = reason || text('Check the EisenScript syntax.','Confira a sintaxe do EisenScript.')+' '+diagnostic(error || '')
    }
    worker = new Worker(new URL('./editor-worker.js',import.meta.url))
    timer = setTimeout(()=>fail('limit'),5000)
    worker.onerror = () => fail('limit')
    worker.onmessage = ({data:{error,bytes}}) => {
      if (!bytes) return fail(error)
      try {
        const count = replace(bytes,script===original)
        $('number').textContent = $('number').textContent.split(' · ')[0]+' · '+
          count.toLocaleString(locale)+text(' objects',' peças')
        $('status').textContent = ''
        $('command').hidden = true
        applied = script
        feedback.textContent = count.toLocaleString(locale)+text(' objects applied.',' objetos aplicados.')
        if (source.value !== applied) dirty()
        stop()
        done(true)
      } catch { fail('count') }
    }
    worker.postMessage({source:data,seed},[data.buffer])
  }
  $('download').onclick = () => {
    if (source.value !== applied) {
      feedback.textContent = text('Apply your changes before downloading.','Aplique as mudanças antes de baixar.')
      return
    }
    const link = document.createElement('a')
    link.href = URL.createObjectURL(new Blob([source.value,originalFloor() ? floorCode : ''],{type:'text/plain'}))
    link.download = filename
    link.click()
    setTimeout(()=>URL.revokeObjectURL(link.href),1000)
  }
  return {
    filename,
    get commandSource() {
      const path = this.edited ? filename : 'docs/3d/data/'+file
      return path+(seed===2 ? ' --seed 2' : '')+(id==='stonehenge' ? '' : ' --es-srgb')
    },
    get script() { return applied === original ? undefined : applied },
    async restore(script) {
      await load()
      if (!original || abort.signal.aborted) return false
      source.value = script ?? original
      dirty()
      if (source.value === applied) return true
      return new Promise(resolve=>build(resolve))
    },
    async sceneText(includeFloor) {
      if (this.edited) return applied
      if (applied !== undefined) return applied+(includeFloor ? floorCode : '')
      const res = await fetch('./data/'+file)
      if (!res.ok) throw Error()
      return await res.text()+(includeFloor ? floorCode : '')
    },
    get edited() { return applied !== original },
    get pending() { return original && applied !== source.value },
    dispose() {
      stop()
      abort.abort()
      panel.hidden = toggle.hidden = true
      toggle.setAttribute('aria-expanded','false')
      toggle.onclick = source.oninput = apply.onclick = $('original').onclick = $('download').onclick = null
    }
  }
}
