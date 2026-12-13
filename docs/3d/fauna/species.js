import * as T from 'three'
import {decode} from '../viewer.js'

const {sin,cos,PI,sqrt,pow}=Math, tau=PI*2
const V=T.Vector3
function random(seed) {
  return ()=> (seed=Math.imul(1664525,seed)+1013904223>>>0)/4294967296
}

// Cada lote reutiliza a mesma geometria. A posição e a orientação dos elos
// são calculadas em 3D antes da projeção, inclusive nas fitas vistas de perfil.
function batch(parent,count,geometry=new T.BoxGeometry(),options={}) {
  const material=new T.MeshStandardMaterial({roughness:.39,metalness:.16,...options})
  const mesh=new T.InstancedMesh(geometry,material,count)
  mesh.instanceMatrix.setUsage(T.DynamicDrawUsage)
  mesh.frustumCulled=false
  parent.add(mesh)
  let i=0
  const temp=new T.Object3D(), up=new V(0,1,0), delta=new V(), color=new T.Color()
  function write(tint) {
    temp.updateMatrix()
    mesh.setMatrixAt(i,temp.matrix)
    mesh.setColorAt(i++,color.set(tint))
  }
  function dot(x,y,z,w,tint,h=w,d=w,rx=0,ry=0,rz=0) {
    temp.position.set(x,y,z)
    temp.scale.set(w,h,d)
    temp.rotation.set(rx,ry,rz)
    write(tint)
  }
  function rod(a,b,w,tint,depth=w,gap=1) {
    delta.subVectors(b,a)
    const length=delta.length()
    temp.position.copy(a).addScaledVector(delta,.5)
    temp.scale.set(w,length*gap,depth)
    temp.quaternion.setFromUnitVectors(up,delta.normalize())
    write(tint)
  }
  function done(){
    if(i>count) throw Error('Lote de instâncias excedido')
    mesh.count=i
    i=0
    mesh.instanceMatrix.needsUpdate=mesh.instanceColor.needsUpdate=true
  }
  return {mesh,dot,rod,done}
}

function pearl(parent,color,r,x=0,y=0,z=0) {
  const m=new T.Mesh(new T.IcosahedronGeometry(r,3),new T.MeshStandardMaterial({
    color,emissive:color,emissiveIntensity:.45,metalness:.25,roughness:.23
  }))
  m.position.set(x,y,z)
  parent.add(m)
  // Halo radial no plano da câmera, com o centro preso à anatomia.
  const map=document.createElement('canvas')
  map.width=map.height=96
  const ctx=map.getContext('2d')
  const light=ctx.createRadialGradient(48,48,0,48,48,48)
  light.addColorStop(0,'#ffffffff')
  light.addColorStop(.27,'#ffffff72')
  light.addColorStop(.56,'#ffffff24')
  light.addColorStop(1,'#ffffff00')
  ctx.fillStyle=light
  ctx.fillRect(0,0,96,96)
  const halo=new T.Sprite(new T.SpriteMaterial({map:new T.CanvasTexture(map),color,depthWrite:false,
    blending:T.AdditiveBlending,transparent:true}))
  halo.scale.setScalar(r*7)
  m.add(halo)
  return m
}

async function kite(root,signal){
  const res=await fetch('./data/kite-reflexo.cub',{signal})
  if(!res.ok)throw Error('Não foi possível carregar as fitas.')
  const buffer=await new Response(res.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer()
  signal.throwIfAborted()
  const {scene}=decode(buffer,-1)
  const mesh=scene.getObjectByName('boxes')
  root.add(mesh)
  mesh.material.side=T.FrontSide
  root.rotation.set(-1.33,.4,.18)
  const move=swimmer(mesh)
  return t=>move(t)
}

function swimmer(mesh, length=132, grid=10) {
  if (mesh.count !== grid*grid*length) throw Error('Geometria inesperada')
  const sources = []
  const half = new T.Vector3(.5,.5,.5)
  let previous
  for (let i=0;i<mesh.count;i++) {
    const matrix = new T.Matrix4()
    mesh.getMatrixAt(i,matrix)
    const center = half.clone().applyMatrix4(matrix)
    const step = i%length ? center.clone().sub(previous) : center
    sources.push({step,matrix})
    previous = center
  }
  mesh.instanceMatrix.setUsage(T.DynamicDrawUsage)
  mesh.frustumCulled = false
  const rot = new T.Matrix4(), m = new T.Matrix4(), euler = new T.Euler()
  const center = new T.Vector3(), delta = new T.Vector3()
  return time => {
    for (let i=0;i<mesh.count;i++) {
      const {step,matrix} = sources[i]
      const j = i%length, strand = Math.floor(i/length)
      const s = j/(length-1)
      const phase = time*1.65 - s*8 + .24*(strand%grid) + .16*Math.floor(strand/grid)
      const amp = .58 * Math.min(1, s*3)**2
      rot.makeRotationFromEuler(euler.set(0,amp*Math.sin(phase),amp*.78*Math.cos(phase+time*.35)))
      if (!j) center.copy(step)
      else center.add(delta.copy(step).applyMatrix4(rot))
      m.multiplyMatrices(rot,matrix).setPosition(center)
      m.multiply(translation)
      mesh.setMatrixAt(i,m)
    }
    mesh.instanceMatrix.needsUpdate = true
    mesh.position.set(0,Math.sin(time*.48)*1.4,Math.sin(time*.83)*1.2)
    mesh.rotation.set(.09*Math.sin(time*.5),.075*Math.cos(time*.83),.08*Math.sin(time*.48))
  }
}
const translation = new T.Matrix4().makeTranslation(-.5,-.5,-.5)

// Um quarto de volta multiplica o raio pela razão áurea.
function nautilus(root){
  const shell=batch(root,180*34), feelers=batch(root,14*42)
  const phi=(1+sqrt(5))/2, a=new V(), b=new V()
  root.rotation.set(-.24,-.42,.33)
  for(let j=0;j<180;j++){
    const u=(j-179)*.079, r=pow(phi,u/(PI/2))*3
    for(let k=0;k<34;k++){
      const v=k*tau/34, h=r*(1+.405*cos(v)), size=.073*r
      const tint=j%9===0?0x552b36:k%8===0?0xffbb65:j%9===1?0xd97639:0xffebc2
      shell.dot(h*cos(u),h*sin(u),.43*r*sin(v),size,tint,size*1.12,size,-v,0,u)
    }
  }
  shell.done()
  pearl(root,0xff8e44,.84,3,.03,0)
  return t=>{
    root.scale.setScalar(1+.037*sin(1.7*t))
    for(let i=0;i<14;i++){
      const th=i*tau/14
      a.set(3+.66*cos(th),0,.66*sin(th))
      for(let j=0;j<42;j++){
        const s=(j+1)/42
        b.set(3+(.66+s)*cos(th)-s*s*1.7+s*.36*sin(5*s+t+th),
          s*(2.6+.55*cos(3*th))+.4*s*sin(t+th),(.66+s)*sin(th)+s*.4*cos(5*s+t+th))
        feelers.rod(a,b,.14*(1-.94*s),j%6===0?0xff9952:0xffdfb6)
        a.copy(b)
      }
    }
    feelers.done()
  }
}

function medusa(root){
  const crown=batch(root,400,undefined,{transparent:true,opacity:.54,depthWrite:false,roughness:.15,metalness:.32})
  const legs=batch(root,32*64), glow=pearl(root,0x64fff9,.58,0,1.42)
  function sponge(x,y,z,size,n){
    if(!n) return crown.dot(x,y,z,size*.92, y>1.6?0x8dfafc:0x418dc0)
    for(let i=-1;i<=1;i++)for(let j=-1;j<=1;j++)for(let k=-1;k<=1;k++){
      if(Math.abs(i)+Math.abs(j)+Math.abs(k)>=2)
        sponge(x+i*size/3,y+j*size/3,z+k*size/3,size/3,n-1)
    }
  }
  sponge(0,1.42,0,2.8,2)
  crown.done()
  root.rotation.set(.25,-.43,.11)
  const a=new V(), b=new V()
  return t=>{
    const beat=sin(t*2)
    glow.material.emissiveIntensity=1.1+.86*beat
    glow.scale.setScalar(.92+.18*beat)
    crown.mesh.scale.set(1+.05*beat,1,1+.05*beat)
    for(let i=0;i<32;i++){
      const u=i*tau/32, base=1.12*(1+.05*beat)/Math.max(Math.abs(cos(u)),Math.abs(sin(u)))
      a.set(base*cos(u),.07,base*sin(u))
      for(let j=1;j<=64;j++){
        const s=j/64, phi=u+.36*sin(s*7-t+u)*s
        const r=base*(1-.38*s)+.24*sin(10*s-2*t+u)*s
        b.set(r*cos(phi)+.66*s*sin(6*s-t),.07-s*(3.3+1.05*sin(7*u)+.19*beat),r*sin(phi))
        legs.rod(a,b,(1-.88*s)*(i%4?.044:.098),j%12===0||i%4===0?0xadfff4:0x429cd1)
        a.copy(b)
      }
    }
    legs.done()
  }
}

function ray(root){
  const ribbon=batch(root,144*14), fins=batch(root,3*65)
  const a=new V(), b=new V()
  root.rotation.set(.65,.15,.21)
  return t=>{
    for(let i=0;i<144;i++){
      const u=i*tau/144, twist=u/2+.45*sin(t)
      for(let k=0;k<14;k++){
        const v=(k-6.5)*.13, r=2+v*cos(twist)
        const x=r*cos(u), z=r*sin(u)
        const y=v*sin(twist)+.52*sin(t*1.6-2*z)*Math.abs(cos(u))
        const edge=k===0||k===13
        ribbon.dot(1.31*x,y,z,.14,edge?0x67ebe9:(Math.floor(i/4)+Math.floor(k/2))%2?0xfff4db:0x101826,
          .065,.132,0,-u,-twist)
      }
    }
    ribbon.done()
    for(let i=-1;i<=1;i++){
      a.set(0,0,-2)
      for(let j=1;j<=65;j++){
        const s=j/65
        b.set(s*(.55*i+.51*sin(6*s-t)),s*.47*cos(8*s-t),-2-s*(3.2-Math.abs(i)*.7))
        fins.rod(a,b,.078*(1-.92*s),i===0?0x93fcff:0xa1bbc2)
        a.copy(b)
      }
    }
    fins.done()
  }
}

// Inversão da transposição de bits de Skilling para uma curva de Hilbert 3D.
export function hilbert(index,bits=3){
  const x=[0,0,0]
  for(let bit=0;bit<bits;bit++)for(let k=0;k<3;k++)
    x[k]|=((index>>(bit*3+2-k))&1)<<bit
  const gray=x[2]>>1
  x[2]^=x[1]; x[1]^=x[0]; x[0]^=gray
  for(let q=2;q<1<<bits;q*=2){
    for(let k=2;k>=0;k--){
      if(x[k]&q)x[0]^=q-1
      else{
        const swap=(x[0]^x[k])&(q-1)
        x[0]^=swap
        x[k]^=swap
      }
    }
  }
  return x
}

function serpent(root){
  const path=Array.from({length:512},(_,i)=>new V(...hilbert(i)).addScalar(-3.5))
  const body=batch(root,2*512), a=new V(), b=new V()
  const eye=pearl(root,0xffd771,.48)
  root.rotation.set(.42,-.55,.14)
  return t=>{
    const head=255.5+255.49*sin(t*.35)
    // A onda cruza cada joelho da curva sem saltar entre trechos distantes.
    eye.position.lerpVectors(path[Math.floor(head)],path[Math.ceil(head)],head%1)
    for(let i=0;i<512;i++){
      a.copy(path[i])
      const age=(head-i)*Math.tanh(8*cos(t*.35))
      const pulse=Math.exp(-Math.abs(head-i)*.017)
      const w=.13+.47*pulse
      const tint=Math.abs(head-i)<14?0xffef95:age<0?0x346398:0xff7335
      body.dot(a.x,a.y,a.z,w,tint)
      if(i)body.rod(b,a,w*.91,tint)
      b.copy(a)
    }
    body.done()
  }
}

// Células de Voronoi obtidas cortando o contorno da pétala pelas mediatrizes.
function bloom(root){
  const petals=[], rand=random(83)
  const seeds=Array.from({length:28},()=>[(rand()-.5)*1.25,.1+rand()*2.9])
  const cells=seeds.map(([x,y])=>{
    let poly=Array.from({length:32},(_,i)=>[.71*cos(i*tau/32),1.52+1.52*sin(i*tau/32)])
    for(const [u,v] of seeds){
      if(x===u&&y===v)continue
      const side=([a,b])=>(u-x)*(a-(x+u)/2)+(v-y)*(b-(y+v)/2)
      const out=[]
      poly.forEach((p,i)=>{
        const q=poly[(i+1)%poly.length], s=side(p), e=side(q)
        if(s<=0)out.push(p)
        if((s<=0)!==(e<=0))out.push([p[0]+(q[0]-p[0])*s/(s-e),p[1]+(q[1]-p[1])*s/(s-e)])
      })
      poly=out
    }
    return poly
  })
  for(let layer=0;layer<2;layer++){
    const vertices=[],colors=[]
    cells.forEach((poly,k)=>{
      if(poly.length<3)return
      const center=poly.reduce((p,[x,y])=>[p[0]+x/poly.length,p[1]+y/poly.length],[0,0])
      const c=new T.Color([0x65dbe3,0x9373ee,0xff90c7,0x657cf0,0xf2bcff][(k+layer)%5])
      const vertex=([x,y],z)=>{
        x=.95*x+.05*center[0]; y=.95*y+.05*center[1]
        vertices.push(x,y,.14*y*y+z)
        colors.push(c.r,c.g,c.b)
      }
      poly.forEach((p,i)=>{vertex(center,.085);vertex(p,0);vertex(poly[(i+1)%poly.length],0)})
    })
    const geom=new T.BufferGeometry()
    geom.setAttribute('position',new T.Float32BufferAttribute(vertices,3))
    geom.setAttribute('color',new T.Float32BufferAttribute(colors,3))
    geom.computeVertexNormals()
    const mat=new T.MeshPhysicalMaterial({vertexColors:true,side:T.DoubleSide,roughness:.13,
      transparent:true,opacity:.74,depthWrite:false,clearcoat:1,iridescence:.9})
    for(let i=0;i<9;i++){
      const hinge=new T.Group(), petal=new T.Mesh(geom,mat)
      hinge.rotation.z=(i+layer*.5)*tau/9
      hinge.add(petal);root.add(hinge)
      petal.scale.setScalar(layer?.69:1)
      petals.push({petal,i,layer})
    }
  }
  const heart=pearl(root,0xff9958,.48,0,0,.5)
  root.rotation.y=-.17
  return (t,near)=>{
    heart.scale.setScalar(.95+.1*sin(2.4*t))
    petals.forEach(({petal,i,layer})=>{
      petal.rotation.x=.09+layer*.36+.34*sin(.78*t+i*.31)-near*.48
    })
    root.rotation.z=t*.1
  }
}

// Em cada costela do Leviatã, retira-se o terço central de cada arco.
function leviathan(root){
  const ribs=batch(root,48*4*8), spine=batch(root,48)
  const sectors=[]
  function split(a,b,n){
    if(n===0){sectors.push((a+b)/2);return}
    const h=(b-a)/3
    split(a,a+h,n-1);split(b-h,b,n-1)
  }
  for(let i=0;i<4;i++)split(i*PI/2,(i+1)*PI/2,3)
  root.rotation.set(.2,-.64,.12)
  // A câmera percorre a mesma linha central usada pelas costelas.
  root.userData.channel=(s,t,out)=>out.set(12*(s-.5),.76*sin(1.18*t-7*s),.86*cos(1.18*t-7*s))
  return t=>{
    for(let i=0;i<48;i++){
      const s=i/47, x=(s-.5)*12, wave=1.18*t-7*s
      const y=.76*sin(wave), z=.86*cos(wave)
      const r=(1.87-.37*s)*(.99-.92*s**3)*(1+.08*sin(wave*2))
      spine.dot(x,y+r,z,.23,0xf7c081,.1,.12)
      sectors.forEach((angle,k)=>{
        const a=angle+.42*sin(wave)
        ribs.dot(x,y+r*cos(a),z+r*sin(a),.214,k%8===0?0xdda656:k%2?0x52868f:0x304762,
          .23*r,.11*r,a)
      })
    }
    spine.done();ribs.done()
  }
}

function moth(root){
  const points=[]
  function gasket(a,b,c,n){
    if(!n){points.push([a,b,c]);return}
    const ab=a.clone().lerp(b,.5),bc=b.clone().lerp(c,.5),ca=c.clone().lerp(a,.5)
    gasket(a,ab,ca,n-1);gasket(ab,b,bc,n-1);gasket(ca,bc,c,n-1)
  }
  gasket(new V(.09,.26,0),new V(3.65,2.6,0),new V(2.82,-.28,0),4)
  gasket(new V(.05,.10,0),new V(2.78,-.41,0),new V(1.28,-2.1,0),4)
  const wings=batch(root,points.length*6)
  const body=batch(root,84)
  const a=new V(), b=new V()
  for(let j=0;j<28;j++){
    const r=.16*(1-j/32)
    body.dot(0,.72-j*.076,0,r*2,j%3?0x413e77:0xffb657,.072,r*2)
    for(const dir of [-1,1]){
      const s=j/27
      body.dot(dir*(.06+.62*s*s),.7+.84*s,.15*sin(s*PI),.036,0xffdda3)
    }
  }
  body.done()
  function flap(v,sign,t,out){
    const angle=.7*sin(t*1.65-.43*v.x+.35*v.y)
    return out.set(sign*v.x*cos(angle),v.y,v.x*sin(angle))
  }
  root.rotation.set(-.16,.13,-.12)
  return t=>{
    for(const side of [-1,1])points.forEach((tri,k)=>{
      for(let j=0;j<3;j++){
        flap(tri[j],side,t,a)
        flap(tri[(j+1)%3],side,t,b)
        wings.rod(a,b,.039,k%9===0?0xffbe67:k<81?0xb6a5ff:0x59dfdc)
      }
    })
    wings.done()
  }
}

function jelly(root){
  const cage=batch(root,48), legs=batch(root,8*48)
  const vertices=Array.from({length:16},()=>new V())
  const a=new V(),b=new V()
  const core=pearl(root,0xf26de8,.43,0,1.3)
  root.rotation.set(.16,.4,.05)
  return t=>{
    const u=.65*t, v=.39*t
    vertices.forEach((p,i)=>{
      const x=i&1?1:-1,y=i&2?1:-1,z=i&4?1:-1,w=i&8?1:-1
      const k=2.8/(3.4-x*sin(u)-w*cos(u))
      p.set((x*cos(u)-w*sin(u))*k,1.3+y*k,z*k).applyAxisAngle(axisY,v)
      cage.dot(p.x,p.y,p.z,.115,0xffefeb)
    })
    vertices.forEach((p,i)=>{
      for(let bit=1;bit<=8;bit*=2)if(!(i&bit))cage.rod(p,vertices[i|bit],.037,bit===8?0xff82cf:0xa68eff)
    })
    core.scale.setScalar(1+.36*sin(2*t))
    for(let i=0;i<8;i++){
      a.copy(vertices[(i%2)+4*(i>>1)])
      const x=a.x,y=a.y,z=a.z
      for(let j=1;j<=48;j++){
        const s=j/48
        b.set(x+s*.45*cos(t-7*s+i),y-s*(3.35+.33*sin(i)),z+s*.5*sin(t-7*s+i))
        legs.rod(a,b,.055*(1-.85*s),j%5?0x9d68d4:0xffcaef,.035,.83)
        a.copy(b)
      }
    }
    cage.done();legs.done()
  }
}
const axisY=new V(0,1,0)

function hydra(root){
  const twigs=batch(root,9*255), tips=batch(root,9*128,new T.IcosahedronGeometry(.5,1))
  const path=Array.from({length:9},()=>new V())
  const center=pearl(root,0xf99a68,.39)
  function split(t,i,angle,phase,len,n){
    const a=path[n],b=path[n+1]
    const sway=.22*sin(t*1.28-1.1*n+phase)
    b.set(len*cos(angle+sway),len*sin(angle+sway),.45*len*sin(phase+t*.7+n)).add(a)
    twigs.rod(a,b,.19*(.76**n),n<3?0x8c3f54:n<6?0xf58156:0xffc682)
    if(n===7){tips.dot(b.x,b.y,b.z,.074,0xffe9aa);return}
    for(const direction of [-1,1])
      split(t,i,angle+direction*(.37+.15*sin(i+n*.6+t*.52)),phase+direction*.48,len*.76,n+1)
  }
  return t=>{
    center.scale.setScalar(1+.09*cos(2*t))
    for(let i=0;i<9;i++)split(t,i,i*tau/9,i*2.1,1.1,0)
    twigs.done();tips.done()
    root.rotation.y=.42*sin(.4*t)
  }
}

// Teste de escape do Mandelbulb de potência oito. Para cada direção,
// aproxima a primeira superfície encontrada ao entrar na casca.
function bulb(x,y,z) {
  let a=x,b=y,c=z
  for(let j=0;j<9;j++){
    const r=Math.hypot(a,b,c)
    if(r>2)return false
    if(r<1e-8)return true
    const theta=Math.acos(c/r)*8, phi=Math.atan2(b,a)*8, k=r**8
    a=k*sin(theta)*cos(phi)+x;b=k*sin(theta)*sin(phi)+y;c=k*cos(theta)+z
  }
  return true
}

function urchin(root){
  const n=4200
  const shell=batch(root,n,new T.IcosahedronGeometry(.5,0))
  const spikes=batch(root,n,new T.ConeGeometry(.5,1,5))
  const directions=[],a=new V(),b=new V()
  for(let i=0;i<n;i++){
    const h=1-2*(i+.5)/n, phi=i*2.39996323, k=sqrt(1-h*h)
    const dir=new V(k*cos(phi),k*sin(phi),h)
    let r=1.16
    while(r>.35 && !bulb(dir.x*r,dir.y*r,h*r))r-=.033
    directions.push({dir,r,phi})
    a.copy(dir).multiplyScalar(r)
    shell.dot(a.x,a.y,a.z,.092,r>.94?0xc2c3fd:0x434689)
  }
  shell.done()
  pearl(root,0x393174,.65)
  return t=>{
    directions.forEach(({dir,r,phi},i)=>{
      const pulse=.5+.5*sin(t*2-7*dir.y+.45*cos(phi*4))
      a.copy(dir).multiplyScalar(r)
      b.copy(dir).multiplyScalar(r+.04+(.14+(i%7===0?.42:.12))*pulse)
      spikes.rod(a,b,.054,i%7===0?0xff948e:0xb699fc)
    })
    spikes.done()
    root.rotation.set(.3*t,.13*t,.2)
  }
}

function choir(root){
  const n=4608, flock=batch(root,n), rand=random(19)
  const stars=Array.from({length:n},(_,i)=>{
    const u=rand()*tau, s=rand(), x=7*s-3.5
    const r=(1-.82*s)*sin(PI*s)**.45*1.94
    const fin=i%9===0
    const p=new V(x,r*cos(u),r*sin(u))
    if(fin)p.set(2.8+s*.98,(i%2?1:-1)*s*(.6+rand()),rand()*.15)
    return {p,u,s,scatter:new V(rand()*8-4,rand()*5-2.5,rand()*5-2.5),color:i%13===0?0xffda85:rand()<.5?0x5cd6e8:0xe7fff6}
  })
  root.rotation.set(.28,-.26,.02)
  const q=new V()
  return t=>{
    const chaos=(.5-.5*cos(.55*t))**2
    stars.forEach(({p,u,s,scatter,color})=>{
      q.copy(p).lerp(scatter,chaos)
      q.y+=.38*sin(t*1.5-s*6)+chaos*.42*cos(t+u)
      q.z+=s*.72*cos(t*1.5-s*6)+chaos*.45*sin(t+u)
      flock.dot(q.x,q.y,q.z,.051+.026*cos(u+t),color,.053,.056,t+u,s*t,u)
    })
    flock.done()
  }
}

export const builders=[kite,nautilus,medusa,ray,serpent,bloom,leviathan,moth,jelly,hydra,urchin,choir]
