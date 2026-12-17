import {text} from './language.js'

const prefix = 'sunflow-light.scene.'
const $ = id => document.getElementById(id)
const message = value => { $('status').textContent = value }

export function library(snapshot,open) {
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
    for (const button of [rename,remove]) button.setAttribute('aria-label',button.textContent+' '+scene.name)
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
