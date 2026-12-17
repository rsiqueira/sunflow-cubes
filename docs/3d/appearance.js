import * as T from 'three'

const $ = id => document.getElementById(id)

export function appearance(interval,refresh) {
  const ratio = $('ratio'), finish = $('finish'), lighting = $('lighting')
  const az = $('sun-az'), el = $('sun-el')
  const defaults = {ratio:interval?'560x644':'768x432',finish:'concrete',
    lighting:interval?'sun':'studio','sun-az':-66,'sun-el':50}
  const inputs = [ratio,finish,lighting,az,el]
  $('light-mode').hidden = interval
  finish.querySelector('[value="charcoal"]').disabled = interval
  function sync() {
    $('sun-controls').hidden = lighting.value !== 'sun'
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
    get lightArgs() {
      return ' --sun '+az.value+' '+el.value+" --sun-size 34 --sun-power 2.5"+
        " --zenith '#ffffff' --horizon '#ffffff' --ground '#929292' --sun-color '#ffffff'"+
        ' --exposure .44 --bounces 1 --light-samples 16'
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
    dispose() { for (const input of inputs) input.oninput = null }
  }
}

// The floor keeps its own material. Grain is anchored to instance coordinates.
export function sculptureMaterial() {
  const material = new T.MeshPhongMaterial({side:T.DoubleSide,shininess:48})
  const grain = {value:new T.Vector3()}
  material.onBeforeCompile = shader => {
    shader.uniforms.grain = grain
    shader.vertexShader = 'varying vec3 blockPoint;\n'+shader.vertexShader.replace(
      '#include <begin_vertex>', '#include <begin_vertex>\nblockPoint = (instanceMatrix * vec4(position,1.0)).xyz;')
    shader.fragmentShader = 'varying vec3 blockPoint; uniform vec3 grain;\n'+shader.fragmentShader.replace(
      '#include <color_fragment>', `#include <color_fragment>
      float amount = diffuseColor.r < .1 ? grain.y : grain.z;
      if (amount > 0.) {
        vec3 cell = floor(blockPoint * grain.x);
        float speckle = fract(sin(dot(cell,vec3(12.9898,78.233,37.719))) * 43758.5453);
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
