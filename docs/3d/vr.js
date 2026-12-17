import * as T from 'three'

// Local tracking starts near the headset. Keep the gallery horizon level
// and leave the desktop camera untouched when the headset takes over.
export function headset(renderer,scene,camera,controls,spin,resize,signal) {
  const button = document.getElementById('vr')
  button.hidden = true
  if (!isSecureContext || !navigator.xr) return
  navigator.xr.isSessionSupported('immersive-vr').then(ok=>{
    if (!signal.aborted) button.hidden = !ok
  }).catch(()=>{})
  let session
  const xr = renderer.xr
  function finish() {
    xr.removeEventListener('sessionend',finish)
    renderer.setAnimationLoop(null)
    xr.enabled = false
    session = null
    if (signal.aborted) return
    controls.enabled = true
    button.disabled = false
    resize()
  }
  button.disabled = false
  button.onclick = async()=>{
    button.disabled = true
    try {
      session = await navigator.xr.requestSession('immersive-vr')
      if (signal.aborted) return session.end()
      spin(false)
      document.getElementById('spin').ariaPressed = 'false'
      controls.enabled = false
      const rig = new T.Group()
      rig.position.copy(camera.position)
      const heading = controls.target.clone().sub(camera.position)
      rig.rotation.set(Math.PI/2,0,Math.atan2(-heading.x,heading.y),'ZXY')
      const head = new T.PerspectiveCamera(60,1,camera.near,camera.far)
      rig.add(head)
      rig.updateMatrixWorld()
      xr.enabled = true
      xr.setReferenceSpaceType('local')
      xr.addEventListener('sessionend',finish)
      await xr.setSession(session)
      if (session && !signal.aborted) renderer.setAnimationLoop(()=>renderer.render(scene,head))
    } catch {
      if (signal.aborted) return
      if (session) await session.end().catch(()=>{})
      if (session) finish()
      button.disabled = false
      const {text} = await import('./language.js')
      document.getElementById('status').textContent = text('Could not start VR.','Não foi possível iniciar a RV.')
    }
  }
  signal.addEventListener('abort',()=>{
    button.hidden = true
    button.onclick = null
    session?.end().catch(()=>{})
  },{once:true})
}
