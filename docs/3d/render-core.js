// The input is the gallery's own CLI template, never a shell or user script.
export function prepareJob(command,source,size) {
  const [width,height] = size.split('x').map(Number)
  const args = command.slice(command.indexOf(' ')+1).split(' -o ')[0]
    .replaceAll("'","").replace(/--size \d+x\d+/, '--size '+size)
  if (source instanceof ArrayBuffer) {
    const header = new TextEncoder().encode(args+'\n')
    const input = new Uint8Array(header.length+source.byteLength)
    input.set(header)
    input.set(new Uint8Array(source),header.length)
    return {width,height,input}
  }
  return {width,height,input:args+'\n'+source}
}

export function renderer(module,input) {
  const {exports:w} = new WebAssembly.Instance(module)
  const bytes = typeof input==='string' ? new TextEncoder().encode(input) : input
  const ptr = w.input(bytes.length)
  if (!ptr) throw Error('input')
  new Uint8Array(w.memory.buffer,ptr,bytes.length).set(bytes)
  const side = w.start()
  if (!side) throw Error('scene')
  return {
    side,
    tile({x,y,width,height,scale}) {
      const start = w.tile(x,y,scale)
      const rgb = new Uint8Array(w.memory.buffer,start,width*height*3)
      const pixels = new Uint8ClampedArray(width*height*4)
      for (let i=0,j=0;i<rgb.length;i+=3,j+=4) {
        pixels[j]=rgb[i]
        pixels[j+1]=rgb[i+1]
        pixels[j+2]=rgb[i+2]
        pixels[j+3]=255
      }
      return pixels
    }
  }
}

export function tiles(width,height,side,scale) {
  const w = Math.max(2,Math.ceil(width/scale)), h = Math.max(2,Math.ceil(height/scale))
  const list = []
  for (let y=0;y<h;y+=side) {
    for (let x=0;x<w;x+=side) {
      list.push({x,y,width:Math.min(side,w-x),height:Math.min(side,h-y),scale})
    }
  }
  const distance = ({x,y}) => (x+side/2-w/2)**2+(y+side/2-h/2)**2
  return list.sort((a,b)=>distance(b)-distance(a))
}

// Keep exact aspect ratios at every step, including the icon preset.
export function sizes(base) {
  const [w,h] = base.split('x').map(Number)
  const gcd = (a,b) => b ? gcd(b,a%b) : a
  const unit = gcd(w,h)
  const x = w/unit, y = h/unit
  const fit = limit=>{
    const factor = Math.floor(limit/Math.max(x,y))
    return x*factor+'x'+y*factor
  }
  const larger = base==='560x644' ? ['1000x1150','1600x1840','3200x3680'] : [1280,1920,3840].map(fit)
  return [fit(256),base,...larger]
}
