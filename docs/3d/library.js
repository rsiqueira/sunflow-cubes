import {text} from './language.js'

const prefix = 'sunflow-light.scene.'
const $ = id => document.getElementById(id)
const message = value => { $('status').textContent = value }

export function library(snapshot,open) {
  const dialog = $('scene-json')
  function serialize(scenes) {
    return JSON.stringify({format:'sunflow-light',version:1,
      scenes:scenes.map(({thumbnail,...scene})=>scene)},null,2)
  }
  function download(scenes,name) {
    const link = document.createElement('a')
    link.href = URL.createObjectURL(new Blob([serialize(scenes)],{type:'application/json'}))
    link.download = name+'.json'
    link.click()
    setTimeout(()=>URL.revokeObjectURL(link.href),1000)
  }
  function inspect(scene) {
    $('json-title').textContent = scene.name
    $('json-status').textContent = ''
    $('json-text').textContent = serialize([scene])
    $('download-json').onclick = ()=>download([scene],scene.name.replace(/[^a-zA-Z0-9_-]+/g,'-'))
    dialog.showModal()
  }
  $('close-json').onclick = ()=>dialog.close()
  $('copy-json').onclick = async () => {
    try {
      await navigator.clipboard.writeText($('json-text').textContent)
      $('json-status').textContent = text('Copied.','Copiado.')
    } catch {
      window.getSelection()?.selectAllChildren($('json-text'))
      $('json-status').textContent = text('Copy the selected text.','Copie o texto selecionado.')
    }
  }
  function store(key,scene) {
    try {
      if (scene) localStorage.setItem(key,JSON.stringify(scene))
      else localStorage.removeItem(key)
    } catch {
      message(text('Cannot update this browser’s storage. Check free space and site permissions.',
        'Não foi possível atualizar o armazenamento. Confira o espaço e as permissões do site.'))
      return
    }
    refresh()
    message(scene ? text('Saved in My scenes.','Salva em Minhas cenas.') : text('Scene deleted.','Cena excluída.'))
  }
  function card([key,scene]) {
    const item = document.createElement('article')
    function action(label,handler) {
      const button = document.createElement('button')
      button.textContent = label
      button.onclick = handler
      item.append(button)
      return button
    }
    const preview = action(scene.name,()=>open(scene))
    const image = document.createElement('img')
    image.src = scene.thumbnail
    image.alt = ''
    preview.prepend(image)
    const rename = action(text('Rename','Renomear'),()=>{
      const name = prompt(text('Scene name','Nome da cena'),scene.name)?.trim()
      if (name) store(key,{...scene,name})
    })
    const remove = action(text('Delete','Excluir'),()=>{
      if (confirm(text('Delete “','Excluir “')+scene.name+'”?')) store(key,null)
    })
    const json = action(text('View JSON','Ver JSON'),()=>inspect(scene))
    for (const button of [rename,remove,json]) button.setAttribute('aria-label',button.textContent+' '+scene.name)
    return item
  }
  function refresh() {
    const entries = []
    try {
      for (const key of Object.keys(localStorage)) {
        if (!key.startsWith(prefix)) continue
        try {
          const scene = JSON.parse(localStorage.getItem(key))
          if (scene?.name && scene.thumbnail?.startsWith('data:image/jpeg;')) entries.push([key,scene])
        } catch { /* Skip unreadable entries. */ }
      }
    } catch { return }
    entries.sort((a,b)=>b[1].created-a[1].created)
    $('export-library').onclick = ()=>download(entries.map(([,scene])=>scene),'sunflow-light')
    $('scene-list').replaceChildren(...entries.map(card))
    $('library').hidden = !entries.length
  }
  $('save-scene').onclick = () => {
    const scene = snapshot()
    if (!scene) return
    const name = prompt(text('Scene name','Nome da cena'),document.querySelector('h1').textContent)?.trim()
    if (!name) return
    const created = Date.now()
    store(prefix+created,{...scene,name,created})
  }
  window.addEventListener('storage',e=>{ if (!e.key || e.key.startsWith(prefix)) refresh() })
  refresh()
}
