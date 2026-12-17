import {renderer} from './render-core.js'

let engine
self.onmessage = ({data}) => {
  try {
    if (data.module) {
      engine = renderer(data.module,data.input)
      self.postMessage({side:engine.side})
    } else {
      const pixels = engine.tile(data)
      self.postMessage({tile:data,pixels},[pixels.buffer])
    }
  } catch {
    self.postMessage({error:true})
  }
}
