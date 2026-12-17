import {SSAOPass} from './node_modules/three/examples/jsm/postprocessing/SSAOPass.js'

// Draw contact shading over the already rendered canvas. No post-processing
// buffers are allocated until the interactive detail option is selected.
export function occlusion(renderer,scene,camera,samples) {
  if (!renderer.extensions.has('EXT_color_buffer_float')) return null
  const pass = new SSAOPass(scene,camera,1,1,samples)
  pass.renderToScreen = true
  pass.kernelRadius = 1.45
  pass.minDistance = .025/camera.far
  pass.maxDistance = 2.6/camera.far
  return {
    resize(width,height) { pass.setSize(width,height) },
    draw() {
      const shadows = renderer.shadowMap.autoUpdate
      renderer.shadowMap.autoUpdate = false
      try { pass.render(renderer,null,null) }
      finally { renderer.shadowMap.autoUpdate = shadows }
    },
    dispose() {
      pass.ssaoMaterial.uniforms.tNoise.value.dispose()
      pass.ssaoMaterial.dispose()
      pass.dispose()
    }
  }
}
