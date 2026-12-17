// A fresh instance per edit keeps failed or expensive scripts off the UI thread.
self.onmessage = async ({data:{source:data,seed}}) => {
  let w
  try {
    const response = await fetch('./editor.wasm')
    if (!response.ok) throw Error()
    const {instance} = await WebAssembly.instantiate(await response.arrayBuffer())
    w = instance.exports
  } catch {
    self.postMessage({error:'load'})
    return
  }
  const ptr = w.input(data.length)
  new Uint8Array(w.memory.buffer,ptr,data.length).set(data)
  const length = w.compile(seed)
  const start = w.output()
  const bytes = w.memory.buffer.slice(start,start+Math.abs(length))
  if (length <= 0) self.postMessage({error:new TextDecoder().decode(bytes)})
  else self.postMessage({bytes},[bytes])
}
