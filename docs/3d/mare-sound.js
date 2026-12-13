// Som subaquático sintetizado no primeiro gesto. O relógio do áudio também
// para quando a aba é ocultada, sem acumular eventos durante a pausa.
export function oceanSound() {
  const ctx = new AudioContext()
  const master = ctx.createGain()
  master.gain.value = 0
  master.connect(ctx.destination)
  const buffer = ctx.createBuffer(1, ctx.sampleRate * 7, ctx.sampleRate)
  const samples = buffer.getChannelData(0)
  for (let i=0; i<samples.length; i++) samples[i] = (Math.random()*2-1)*.065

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
  // Um eco curto e escuro une as notas sem repetir a correnteza.
  const voices = ctx.createGain(), echo = ctx.createDelay()
  const returnLevel = ctx.createGain(), lowpass = ctx.createBiquadFilter()
  echo.delayTime.value = .52
  lowpass.frequency.value = 1150
  returnLevel.gain.value = .24
  voices.connect(master)
  voices.connect(echo).connect(lowpass).connect(returnLevel).connect(master)
  returnLevel.connect(echo)

  function note(at, from, to, duration, level, pan, attack) {
    if (level <= 0) return // No abismo, o harmônico mais agudo desaparece.
    const voice = ctx.createOscillator(), envelope = ctx.createGain()
    const stereo = ctx.createStereoPanner()
    stereo.pan.value = pan
    voice.frequency.setValueAtTime(from,at)
    voice.frequency.exponentialRampToValueAtTime(to,at+duration)
    envelope.gain.setValueAtTime(0,at)
    envelope.gain.linearRampToValueAtTime(level,at+attack)
    envelope.gain.exponentialRampToValueAtTime(level*.07,at+duration*.82)
    envelope.gain.linearRampToValueAtTime(0,at+duration)
    voice.connect(envelope).connect(stereo).connect(voices)
    voice.start(at)
    voice.stop(at+duration)
  }
  // Quatro frases em ré menor. A resposta muda de lado.
  const phrases = [
    [146.83, 440, 523.25, 587.33, 392],
    [130.81, 392, 440, 349.23, 293.66],
    [98, 293.66, 392, 523.25, 440],
    [110, 349.23, 329.63, 293.66, 220]
  ]
  const beats = [0, .82, 1.36, 2.64]
  let bubbles=.42, song=0, call=0, near=false, lastLight

  function update(light, baby, pan) {
    const now=ctx.currentTime
    if (lastLight!==light) {
      left.setTargetAtTime(95+light*210,now,.6)
      right.setTargetAtTime(135+light*260,now,.6)
      lowpass.frequency.setTargetAtTime(570+light*1200,now,.4)
      lastLight=light
    }
    if (now>=bubbles) {
      const side=Math.random()*1.6-.8
      for(let i=0;i<3;i++) {
        const f=610+Math.random()*480
        note(now+i*.14,f,f*1.55,.16,.052,side,.009)
      }
      bubbles=now+2+Math.random()*4
    }
    if (now>=song) {
      const [bass,...melody]=phrases[call++%phrases.length]
      note(now,bass*.985,bass,5.3,.15,-.2,.65)
      note(now,bass*2,bass*2.005,4.6,.075,.19,.48)
      melody.forEach((f,i)=>{
        const at=now+beats[i], side=(i-1.5)*.23
        note(at,f,f,2.5,.16,side,.045)
        note(at,f*2.006,f*2,.94,.038,side,.018)
        note(at,f*3.01,f*3,.45,.018*light,side,.012)
      })
      song=now+4.25
    }
    if (baby && !near) {
      note(now+.2,520,660,.57,.078,pan,.13)
      note(now+.62,680,587.33,.94,.068,pan,.16)
    }
    near=baby
  }
  let timer
  function enable(on) {
    clearTimeout(timer)
    if (on) ctx.resume()
    master.gain.setTargetAtTime(on ? .65 : 0,ctx.currentTime,.045)
    if (!on) timer=setTimeout(()=>ctx.suspend(),240)
  }
  // No bestiário, cada espécie tem registro, intervalo e cadência próprios.
  function signal(f, species) {
    const now=ctx.currentTime
    const ratio=[1.5,1.25,2,.75,1.125,1.333,.5,1.6,1.414,1.2,.667,1.875][species]
    const length=species%3+2
    for(let i=0;i<length;i++){
      const start=now+i*(.19+.045*(species%5))
      const pitch=f*(i%2?ratio:1)
      note(start,pitch,pitch*(1+.1*Math.sin(species+i)),1.65,.092,i%2?.58:-.58,.18)
      note(start,pitch*2,pitch*2.02,.86,.035,0,.11)
    }
  }
  return {update,enable,call:signal,time:()=>ctx.currentTime}
}
