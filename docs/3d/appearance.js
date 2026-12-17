import * as T from 'three'

const $ = id => document.getElementById(id)

export function appearance(interval,refresh) {
  const ratio = $('ratio'), finish = $('finish'), lighting = $('lighting')
  const az = $('sun-az'), el = $('sun-el')
  const samples = $('samples'), tone = $('tone')
  const defaults = {tone:'soft',samples:'16',ratio:interval?'560x644':'768x432',finish:'concrete',
    lighting:interval?'sun':'studio','sun-az':-66,'sun-el':50}
  const inputs = [ratio,finish,lighting,az,el,samples,tone]
  $('light-mode').hidden = interval
  $('png-light').hidden = !interval
  finish.querySelector('[value="charcoal"]').disabled = interval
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
    formats.forEach((button,i)=>button.ariaPressed = String(i===ratio.selectedIndex))
    $('light-quality').hidden = $('sun-controls').hidden = lighting.value !== 'sun'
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
    sync()
  }
  restore()
  for (const input of inputs) input.oninput = () => { sync(); refresh() }
  return {
    get aspect() { const [x,y] = ratio.value.split('x'); return x/y },
    get size() { return ratio.value },
    get label() { return ratio.selectedOptions[0].textContent.split(' · ')[0]+' · '+finish.selectedOptions[0].textContent },
    get finish() { return finish.value },
    get sunlight() { return lighting.value === 'sun' },
    get az() { return +az.value },
    get el() { return +el.value },
    lightArgs(floor) {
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
        const colors = interval ? ['#ffffff'] : ['#121212','#dbdbdb']
        return colors.map(hex=>" --material '"+hex+'='+(kind==='grit'?'grit:14':'shiny:.24')+"'").join('')
      }
      return ' --texture '+kind
    },
    save() { return Object.fromEntries(inputs.map(input=>[input.id,input.value])) },
    restore,
    dispose() {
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
