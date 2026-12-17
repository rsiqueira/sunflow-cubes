import * as T from 'three'

const $ = id => document.getElementById(id)

// The fog study shares the landscape geometry but has its own saved views.
export const geometryId = id => id==='kite-nevoa' ? 'kite-reflexo-horizontal' : id

export function appearance(id,aspect,refresh) {
  const interval = id==='intervalo-perspectiva', henge = id==='stonehenge'
  const reflection = geometryId(id).startsWith('kite-reflexo')
  const ratio = $('ratio'), finish = $('finish'), lighting = $('lighting')
  const az = $('sun-az'), el = $('sun-el')
  const sky = $('sky'), top = $('sky-top'), bottom = $('sky-bottom')
  const skies = {
    mist:['#c2c2c2','#fafafa'], graphite:['#282828','#929292'], night:['#000000','#646464']
  }
  function syncSky() {
    if (sky.value==='default') {
      const white = reflection ? '#f2f2f2' : null
      top.value = white ?? '#828282'
      bottom.value = white ?? '#bcbcbc'
    } else if (skies[sky.value]) {
      [top.value,bottom.value] = skies[sky.value]
    }
    const solid = sky.value==='solid' || (sky.value==='default' && top.value===bottom.value)
    bottom.parentElement.hidden = $('sky-top-label').hidden = solid
    $('sky-color-label').hidden = !solid
    $('sky-preview').style.background = solid ? top.value : 'linear-gradient('+top.value+','+bottom.value+')'
  }
  const fog = $('fog'), fogTint = $('fog-tint')
  $('clear-fog').onclick = () => { fog.value = 0; fog.oninput() }
  const samples = $('samples'), tone = $('tone')
  const surface = $('surface'), width = $('floor-width'), depth = $('floor-depth')
  const colors = Array.from(document.querySelectorAll('#colors input'))
  const closest = Array.from(ratio.options).reduce((best,next)=>{
    const diff = o=>{ const [w,h]=o.value.split('x'); return Math.abs(w/h-aspect) }
    return diff(next)<diff(best) ? next : best
  })
  const defaults = {
    fog:'0','fog-tint':'#eeeeee',sky:'default','sky-top':'#828282','sky-bottom':'#bcbcbc',
    surface:reflection?'mirror':henge?'sandstone':'matte',
    'floor-width':interval?240:360,'floor-depth':interval?240:238,
    tone:'shared',samples:'16',ratio:closest.value,finish:henge?'grit':'concrete',
    lighting:reflection?'studio':'sun','sun-az':henge?-54:-66,'sun-el':henge?30:50
  }
  if (id==='kite-nevoa') Object.assign(defaults,{fog:'27',surface:'sandstone',lighting:'sun'})
  for (const color of colors) defaults[color.id] = '#ffffff'
  const inputs = [fog,fogTint,sky,top,bottom,ratio,finish,lighting,az,el,samples,tone,surface,width,depth,...colors]
  $('floor-config').hidden = false
  $('floor-config').onclick = () => {
    const panel = $('floor-panel')
    panel.hidden = !panel.hidden
    $('floor-config').setAttribute('aria-expanded',String(!panel.hidden))
  }
  $('reset-colors').onclick = () => {
    for (const c of colors) c.value = '#ffffff'
    refresh()
  }
  surface.querySelector('[value="mirror"]').hidden = !reflection
  const shared = () => lighting.value==='sun' && tone.value==='shared'
  const tint = id => shared() ? $(id+'-tint').value : '#ffffff'
  function lights() {
    return {
      sun:{az:+az.value,el:+el.value,power:2.15,color:tint('sun')},
      top:{az:0,el:90,power:1.2,color:tint('top')},
      side:{az:36.6693,el:8.53077,power:1.03,color:tint('side')},
      lower:{az:0,el:-90,power:.58,color:tint('lower')},
      ambient:{power:.69,color:tint('ambient')}
    }
  }
  $('light-mode').hidden = !reflection
  finish.querySelector('[value="charcoal"]').disabled = interval || henge
  for (const name of ['grit','shiny']) finish.querySelector('[value="'+name+'"]').disabled = id.startsWith('master-') || id.startsWith('spiral-')
  const formats = Array.from(ratio.options,option=>{
    const button = document.createElement('button')
    const [w,h] = option.value.split('x').map(Number)
    const scale = 32/Math.max(w,h)
    button.style.setProperty('--w',w*scale+'px')
    button.style.setProperty('--h',h*scale+'px')
    button.textContent = option.textContent.split(' · ')[0]
    button.title = option.textContent
    button.setAttribute('aria-label',option.textContent)
    button.onclick = () => { ratio.value = option.value; ratio.oninput() }
    return button
  })
  $('ratio-options').replaceChildren(...formats)
  function sync() {
    syncSky()
    fog.nextElementSibling.textContent = fog.value+'%'
    formats.forEach((button,i)=>button.ariaPressed = String(i===ratio.selectedIndex))
    $('colors').hidden = !shared()
    const mirror = surface.value==='mirror'
    $('mirror-note').hidden = !mirror
    for (const dim of [width,depth]) {
      dim.parentElement.hidden = mirror
      dim.previousElementSibling.textContent = dim.value
    }
    $('light-quality').hidden = $('png-light').hidden = lighting.value !== 'sun'
    $('sun-controls').hidden = false
    $('sun-hint').hidden = lighting.value==='sun'
    for (const slider of [az,el]) {
      const value = slider.value+'°'
      slider.previousElementSibling.textContent = value
      slider.setAttribute('aria-valuetext',value)
    }
  }
  function restore(saved={}) {
    for (const input of inputs) {
      input.value = saved[input.id] ?? defaults[input.id]
      if (!input.value) input.value = defaults[input.id]
    }
    if (reflection && !saved.surface && lighting.value==='sun') surface.value = 'sandstone'
    if (interval && saved.lighting && !saved.tone) tone.value = 'soft'
    sync()
  }
  restore()
  for (const input of inputs) input.oninput = () => {
    if (input===top || input===bottom) sky.value = bottom.parentElement.hidden ? 'solid' : 'gradient'
    if (input===az || input===el) lighting.value='sun'
    if ((input===lighting || input===az || input===el) && lighting.value==='sun' && surface.value==='mirror') surface.value='sandstone'
    if (input===surface && surface.value==='mirror') lighting.value='studio'
    sync()
    refresh()
  }
  return {
    lights,
    get fog() { return {color:fogTint.value,density:(+fog.value)**2/40000} },
    get sky() { return [top.value, sky.value==='solid' ? top.value : bottom.value] },
    get backgroundArgs() {
      const [a,b] = this.sky
      const {density,color} = this.fog
      const atmosphere = density ? " --fog "+density+" '"+color+"'" : ''
      return atmosphere+" --bg '"+a+"'" + (a===b ? '' : " --bg-bottom '"+b+"'")
    },
    get floor() { return {material:surface.value,width:+width.value,depth:+depth.value} },
    get aspect() { const [x,y] = ratio.value.split('x'); return x/y },
    get size() { return ratio.value },
    get label() { return ratio.selectedOptions[0].textContent.split(' · ')[0]+' · '+finish.selectedOptions[0].textContent },
    get finish() { return finish.value },
    get matchKite() { return reflection && shared() },
    get sunlight() { return lighting.value === 'sun' },
    get az() { return +az.value },
    get el() { return +el.value },
    lightArgs(floor) {
      if (shared()) {
        const {sun,top,side,lower,ambient} = lights()
        const fill = l => ' --unshadowed '+[l.az,l.el,l.power].join(' ')+` '${l.color}'`
        return ` --sun ${sun.az} ${sun.el} --sun-size ${reflection ? 4 : 26} --sun-power ${sun.power} --sun-color '${sun.color}'`+
          ` --fill ${top.az} ${top.el} ${top.power} ${reflection ? 6 : 24} --fill-color '${top.color}'`+fill(side)+fill(lower)+
          ` --ambient ${ambient.power} '${ambient.color}' --bounces 1 --bounce-gain .24 --neutral-tones --exposure .34`+
          ' --light-samples '+samples.value+(floor ? " --material '#cecece=diffuse'" : '')
      }
      if (interval && tone.value==='contrast') {
        return ' --sun '+az.value+' '+el.value+" --sun-size 26 --sun-power 2.15"+
          " --zenith '#ffffff' --horizon '#ffffff' --ground '#dddddd' --sun-color '#ffffff'"+
          ' --exposure .35 --bounces 0 --light-samples '+samples.value+
          ' --fill 35 70 1.1 40'+(floor ? " --material '#cecece=diffuse'" : '')
      }
      return ' --sun '+az.value+' '+el.value+" --sun-size 34 --sun-power 2.5"+
        " --zenith '#ffffff' --horizon '#ffffff' --ground '#929292' --sun-color '#ffffff'"+
        ' --exposure .44 --bounces 1 --light-samples '+samples.value
    },
    get materialArgs() {
      const kind = finish.value
      if (kind === 'matte') return ''
      if (kind === 'fine') return ' --texture .09 32'
      if (kind === 'grit' || kind === 'shiny') {
        const colors = interval ? ['#ffffff'] : henge ? ['#848484'] :
          id==='kite-ss' ? ['#393939','#efefef'] : id==='binary-kite' ? ['#000000','#b3b3b3'] : ['#121212','#dbdbdb']
        return colors.map(hex=>" --material '"+hex+'='+(kind==='grit'?(henge?'grit:18':'grit:14'):'shiny:.24')+"'").join('')
      }
      return ' --texture '+kind
    },
    save() { return Object.fromEntries(inputs.map(input=>[input.id,input.value])) },
    restore,
    dispose() {
      $('clear-fog').onclick = $('floor-config').onclick = $('reset-colors').onclick = null
      $('floor-panel').hidden = $('floor-config').hidden = true
      $('floor-config').setAttribute('aria-expanded','false')
      $('ratio-options').replaceChildren()
      for (const input of inputs) input.oninput = null
    }
  }
}

// The floor keeps its own material. Grain is anchored to instance coordinates.
export function sculptureMaterial() {
  const material = new T.MeshPhongMaterial({side:T.DoubleSide,shininess:48})
  const grain = {value:new T.Vector3()}
  const high = {value:false}
  material.detailed = enabled => { high.value=enabled }
  material.onBeforeCompile = shader => {
    shader.uniforms.grain = grain
    shader.uniforms.fineSurface = high
    shader.vertexShader = 'varying vec3 blockPoint;\n'+shader.vertexShader.replace(
      '#include <begin_vertex>', '#include <begin_vertex>\nblockPoint = (instanceMatrix * vec4(position,1.0)).xyz;')
    shader.fragmentShader = `
      varying vec3 blockPoint;
      uniform vec3 grain;
      uniform bool fineSurface;
      float speck(vec3 p) {
        p = fract(p * vec3(.1031, .11369, .13787));
        p += dot(p, p.yzx + 19.19);
        return fract((p.x + p.y) * p.z);
      }
      float stone(vec3 p) {
        vec3 q = floor(p), f = smoothstep(vec3(0.),vec3(1.),fract(p));
        vec3 x=vec3(1,0,0), y=vec3(0,1,0), z=vec3(0,0,1);
        return mix(mix(mix(speck(q),speck(q+x),f.x),mix(speck(q+y),speck(q+x+y),f.x),f.y),
          mix(mix(speck(q+z),speck(q+x+z),f.x),mix(speck(q+y+z),speck(q+x+y+z),f.x),f.y),f.z);
      }
    `+shader.fragmentShader.replace(
      '#include <color_fragment>', `#include <color_fragment>
      float amount = diffuseColor.r < .1 ? grain.y : grain.z;
      if (amount > 0.) {
        vec3 cell = blockPoint * grain.x;
        float speckle = speck(floor(cell));
        if (fineSurface) {
          vec3 q = mat3(1.,2.,-2.,2.,1.,2.,2.,-2.,-1.) * cell / 3.;
          speckle = stone(q)+.45*(stone(q*.43)-.5)+.18*(stone(q*.12)-.5);
        }
        float fade = 1.0 / (1.0 + length(fwidth(blockPoint)) * grain.x * .15);
        diffuseColor.rgb *= 1.0 + fade * (speckle - 0.5) * amount;
      }`)
  }
  const presets = {fine:[32,.22,.22],concrete:[126,1.25,.24],grit:[14,.82,.65],charcoal:[9,1.1,0]}
  material.setFinish = kind => {
    grain.value.fromArray(presets[kind] ?? [0,0,0])
    material.specular.setScalar(kind==='shiny' ? .52 : 0)
  }
  return material
}
