// Som subaquático sintetizado no primeiro gesto. O relógio do áudio também
// para quando a aba é ocultada, sem acumular eventos durante a pausa.
export function oceanSound() {
  const ctx = new AudioContext()
  const master = ctx.createGain()
  master.gain.value = 0
  master.connect(ctx.destination)
  const buffer = ctx.createBuffer(1, ctx.sampleRate * 7, ctx.sampleRate)
  const samples = buffer.getChannelData(0)
  for (let i=0; i<samples.length; i++) samples[i] = Math.random()*2-1

  function current(pan, rate, period) {
    const noise = ctx.createBufferSource()
    noise.buffer = buffer
    noise.loop = true
    noise.playbackRate.value = rate
    const filter = ctx.createBiquadFilter()
    filter.type = 'bandpass'
    filter.Q.value = .64
    const tide = ctx.createOscillator(), amount = ctx.createGain()
    tide.frequency.value = 1/period
    amount.gain.value = 35
    tide.connect(amount).connect(filter.frequency)
    const stereo = ctx.createStereoPanner()
    stereo.pan.value = pan
    noise.connect(filter).connect(stereo).connect(master)
    tide.start()
    noise.start()
    return filter.frequency
  }
  const left = current(-.72,1,9), right = current(.72,.83,13)
  // Chamados em quintas e oitavas, bolhas com ataque curto e altura ascendente.
  function note(at, from, to, duration, level, pan, attack) {
    const voice = ctx.createOscillator(), envelope = ctx.createGain()
    const stereo = ctx.createStereoPanner()
    stereo.pan.value = pan
    voice.frequency.setValueAtTime(from,at)
    voice.frequency.exponentialRampToValueAtTime(to,at+duration)
    envelope.gain.setValueAtTime(0,at)
    envelope.gain.linearRampToValueAtTime(level,at+attack)
    envelope.gain.exponentialRampToValueAtTime(.00001,at+duration)
    voice.connect(envelope).connect(stereo).connect(master)
    voice.start(at)
    voice.stop(at+duration)
  }
  let bubbles=0, song=0, call=0, near=false
  function update(light, baby, pan) {
    const now=ctx.currentTime
    left.setTargetAtTime(95+light*210,now,.6)
    right.setTargetAtTime(135+light*260,now,.6)
    if (now>=bubbles) {
      const side=Math.random()*1.6-.8
      for(let i=0;i<3;i++) {
        const f=380+Math.random()*540
        note(now+i*.14,f,f*1.68,.13,.018,side,.009)
      }
      bubbles=now+2+Math.random()*4
    }
    if (now>=song) {
      const f=[110,165,146.83,82.41][call++%4]
      note(now,f*.94,f,6,.09,-.3,1.5)
      note(now+.8,f*1.5,f*1.49,5,.044,.32,1.1)
      song=now+7.5
    }
    if (baby && !near) {
      note(now,330,440,1.1,.055,pan,.22)
      note(now+.38,495,440,1.6,.04,pan,.25)
    }
    near=baby
  }
  let timer
  function enable(on) {
    clearTimeout(timer)
    if (on) ctx.resume()
    master.gain.setTargetAtTime(on ? .32 : 0,ctx.currentTime,.045)
    if (!on) timer=setTimeout(()=>ctx.suspend(),240)
  }
  return {update,enable}
}
