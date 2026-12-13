import {english} from './english.js'
import {locale,text} from '../language.js'
import * as T from 'three'
import {OrbitControls} from '../node_modules/three/examples/jsm/controls/OrbitControls.js'
import {builders} from './species.js'
import {catalog} from './catalog.js'
import {oceanSound} from '../mare-sound.js'

const $=q=>document.querySelector(q)
const reduced=matchMedia('(prefers-reduced-motion: reduce)').matches
const canvas=$('canvas'), status=$('[role=status]'), dialog=$('dialog')
const order=[...catalog].sort((a,b)=>a.depth-b.depth)
const current=()=>catalog.find(x=>x.slug===location.hash.slice(1))||catalog[0]
const scene=new T.Scene(),camera=new T.PerspectiveCamera(38,1,.018,140)
let renderer
try {renderer=new T.WebGLRenderer({canvas,antialias:true,alpha:false})}
catch(e){status.textContent='Esta visita precisa de WebGL 2.';throw e}
const controls=new OrbitControls(camera,canvas)
controls.enablePan=false
controls.minDistance=.28
controls.maxDistance=48
const uniforms={clock:{value:0},level:{value:0},aspect:{value:1},tint:{value:new T.Color()}}
const sea=new T.Mesh(new T.PlaneGeometry(2,2),new T.ShaderMaterial({
  depthTest:false,depthWrite:false,uniforms,
  vertexShader:'varying vec2 st; void main(){ st=uv; gl_Position=vec4(position.xy,1.,1.); }',
  fragmentShader:`
    varying vec2 st;
    uniform float clock,level,aspect;
    uniform vec3 tint;
    void main(){
      vec2 p=vec2((st.x-.5)*aspect,st.y);
      float depth=1.-level;
      float angle=atan(p.x-.22,1.61-p.y);
      float u=angle*42.+sin(clock*.31+angle*7.);
      float beams=.5+.23*sin(u)+.15*sin(u*1.73+clock*.29)+.11*cos(u*3.7-clock*.15);
      float glow=exp(-1.45*length(p-vec2(.23,1.21)));
      vec3 water=mix(vec3(.003,.009,.044),vec3(.009,.145,.228),depth*depth);
      water+=vec3(.045,.37,.43)*glow*(.14+.86*depth)*(.4+beams);
      water+=tint*.065*exp(-3.*length(p-vec2(.19,.5)));
      water*=.44+.56*st.y;
      gl_FragColor=vec4(water,1.);
      #include <colorspace_fragment>
    }`
}))
sea.frustumCulled=false;sea.renderOrder=-100
scene.add(sea)
const dust=new T.BufferGeometry(), dots=new Float32Array(6000)
for(let i=0;i<dots.length;i++) dots[i]=(Math.random()-.5)*28
dust.setAttribute('position',new T.BufferAttribute(dots,3))
const plankton=new T.Points(dust,new T.PointsMaterial({color:0xaff8ff,size:.023,opacity:.63,transparent:true,depthWrite:false}))
scene.add(plankton)
scene.fog=new T.FogExp2(0x0b3951,.029)
const key=new T.DirectionalLight(0xffedd3,3.2), rim=new T.DirectionalLight(0x86faff,3.6)
key.position.set(-5,7,3);rim.position.set(3,2,-4)
scene.add(key,rim,new T.HemisphereLight(0xc7f7ff,0x526395,1.45))

let active,request,entry,playing=!reduced,auto=false,elapsed=0,time=0,previous=0
let sound,audible=false,callAt=0
function cleanup(group){
  const resources=new Set()
  group.traverse(m=>{
    if(m.isInstancedMesh)resources.add(m)
    if(m.geometry)resources.add(m.geometry)
    if(m.material?.map)resources.add(m.material.map)
    if(m.material)resources.add(m.material)
  })
  group.removeFromParent()
  resources.forEach(r=>r.dispose())
}
function draw(){
  if(active)renderer.render(scene,camera)
}
function reset(){
  controls.target.set(0,0,0)
  camera.position.set(0,0,9)
  controls.update()
  draw()
}
function resize(){
  const w=canvas.clientWidth,h=canvas.clientHeight
  if(!w||!h)return
  const wide=w>910 && w/h>1.24
  renderer.setPixelRatio(Math.min(devicePixelRatio,w<720?1.25:1.65))
  renderer.setSize(w,h,false)
  uniforms.aspect.value=camera.aspect=w/h
  camera.setViewOffset(w,h,wide?-w*.112:0,w<=910&&h>580?-h*.023:0,w,h)
  if(active){
    const v=wide?.78:w<=610?.46:w<=910?.53:.65
    const k=5.62*Math.min(v,w/h*(wide?.66:.84))
    const zoom=[1.27,1.06,1,1.13,.96,1,1.32,1.05,1,.92,.98,1.03][active.index]
    active.pivot.scale.setScalar(k*(w<=610?Math.min(zoom,1.08):zoom)/active.extent)
  }
  draw()
}
function menu(){
  for(const item of catalog){
    const tick=document.createElement('button')
    tick.title=item.name
    tick.setAttribute('aria-label',item.name)
    const card=document.createElement('button')
    const number=document.createElement('span'),meters=document.createElement('small')
    number.textContent=item.number
    number.style.color=item.color
    meters.textContent=item.depth.toLocaleString(locale)+' m'
    card.append(number,item.name,meters)
    for(const b of [tick,card]){
      b.dataset.slug=item.slug
      b.onclick=()=>{dialog.close();select(item)}
    }
    $('#list').append(card)
    $('#ticks').append(tick)
  }
}
function select(item,automatic=false){
  if(!automatic)toggleDive(false)
  history.replaceState(null,'','#'+item.slug)
  load(item)
}
async function load(item){
  request?.abort()
  const job=request=new AbortController()
  status.textContent='Mergulhando…'
  entry=item
  elapsed=0
  const group=new T.Group()
  try{
    const animate=await builders[item.index](group,job.signal)
    if(job.signal.aborted){cleanup(group);return}
    animate(0,0)
    group.updateMatrixWorld(true)
    const bounds=new T.Box3().setFromObject(group)
    const center=bounds.getCenter(new T.Vector3()),size=bounds.getSize(new T.Vector3())
    const extent=Math.max(size.x,size.y,size.z)
    if(!Number.isFinite(extent)||extent<=0)throw Error('Geometria vazia')
    const pivot=new T.Group()
    group.position.sub(center)
    pivot.add(group)
    if(active)cleanup(active.pivot)
    active={pivot,extent,animate,group,index:item.index}
    scene.add(pivot)
    uniforms.level.value=Math.sqrt(item.depth/6500)
    uniforms.tint.value.set(item.color)
    rim.color.set(item.color)
    scene.fog.color.set(0x11394f).lerp(new T.Color(0x050d20),uniforms.level.value)
    document.documentElement.style.setProperty('--accent',item.color)
    document.documentElement.style.setProperty('--depth',100*item.depth/6200+'%')
    $('h1').textContent=item.name
    document.title=item.name+text(' · Maré Bestiary',' · Bestiário de Maré')
    $('#label').textContent=text('Species ','Espécie ')+item.number+' / 12'
    const [rule,description]=english[item.slug]
    $('#rule').textContent=text(rule,item.rule)
    $('#description').textContent=text(description,item.description)
    $('#meters').textContent=item.depth.toLocaleString(locale)
    document.querySelectorAll('[data-slug]').forEach(b=>b.setAttribute('aria-current',String(b.dataset.slug===item.slug)))
    elapsed=time=callAt=0
    status.textContent=''
    canvas.dataset.species=item.slug
    reset();resize()
  }catch(e){
    cleanup(group)
    if(!job.signal.aborted){console.error(e);status.textContent=text('Could not load this species. Choose another in the bestiary.','Falha ao abrir esta espécie. Escolha outra no bestiário.')}
  }
}
const eye=new T.Vector3(),look=new T.Vector3()
function tick(now){
  if(now-previous<32)return
  const dt=Math.min(.09,(now-previous)/1000)
  previous=now
  if(!active||active.index!==entry.index)return
  time+=dt;elapsed+=dt
  if(auto && elapsed>=17){
    const next=order[order.indexOf(entry)+1]
    if(next){select(next,true);return}
    toggleDive(false)
  }
  uniforms.clock.value=time
  plankton.rotation.y+=dt*.035
  plankton.position.y=Math.sin(time*.23)
  const proximity=auto&&active.index===5 ? .5-.5*Math.cos(elapsed*.37) : T.MathUtils.clamp((9-camera.position.length())/4,0,1)
  active.animate(time,proximity)
  active.pivot.position.y=.064*Math.sin(time*1.2)
  active.pivot.rotation.y=.19*Math.sin(time*.42)
  if(auto && active.index===6){
    const f=T.MathUtils.smoothstep(elapsed,1,16)
    const s=-.08+.76*T.MathUtils.smoothstep(f,.42,1)
    const channel=active.group.userData.channel
    const at=active.group.localToWorld(channel(s,time,eye))
    const ahead=active.group.localToWorld(channel(s+.12,time,look))
    const approach=T.MathUtils.smoothstep(f,0,.45)
    camera.position.set(0,0,9).lerp(at,approach)
    controls.target.set(0,0,0).lerp(ahead,approach)
    controls.update()
  }
  if(audible){
    sound.update(1-uniforms.level.value,false,0)
    if(sound.time()>=callAt){
      sound.call(entry.hz,entry.index)
      callAt=sound.time()+5+entry.index%4
    }
  }
  draw()
}
function running(){
  const run=playing&&!document.hidden&&!dialog.open
  previous=performance.now()
  renderer.setAnimationLoop(run?tick:null)
  sound?.enable(run&&audible)
  $('#play').textContent=playing?text('Pause','Pausar'):text('Play','Animar')
  $('#play').setAttribute('aria-pressed',String(playing))
  $('#dive').setAttribute('aria-pressed',String(auto))
}
function toggleDive(value){
  if(auto&&!value&&active?.index===6)reset()
  auto=value
  if(value)playing=true
  $('#dive').textContent=value?text('Stop dive','Parar mergulho'):text('Automatic dive','Mergulho automático')
  running()
}
function step(dir){select(catalog[(entry.index+dir+catalog.length)%catalog.length])}
$('#open').onclick=()=>{dialog.showModal();running()}
dialog.onclose=running
$('#play').onclick=()=>{playing=!playing;running()}
$('#reset').onclick=()=>{toggleDive(false);reset()}
$('#prev').onclick=()=>step(-1)
$('#next').onclick=()=>step(1)
$('#dive').onclick=()=>{toggleDive(!auto);if(auto)select(order[0],true)}
$('#audio').onclick=()=>{
  try{
    sound??=oceanSound()
    audible=!audible;callAt=0
    if(audible)playing=true
    $('#audio').setAttribute('aria-pressed',String(audible))
    $('#audio').textContent=audible?text('Sound on','Som ligado'):text('Enable sound','Ligar som')
    running()
  }catch{status.textContent=text('Audio unavailable.','Áudio indisponível.')}
}
controls.addEventListener('start',()=>{if(auto)toggleDive(false)})
controls.addEventListener('change',()=>{
  if(!playing&&active){
    active.animate(time,T.MathUtils.clamp((9-camera.position.length())/4,0,1))
    draw()
  }
})
addEventListener('keydown',e=>{
  if(dialog.open||e.altKey||e.ctrlKey||e.metaKey)return
  if(e.key==='ArrowRight')step(1)
  if(e.key==='ArrowLeft')step(-1)
})
addEventListener('hashchange',()=>{toggleDive(false);load(current())})
addEventListener('resize',resize)
document.addEventListener('visibilitychange',running)
menu();resize();load(current());running()
