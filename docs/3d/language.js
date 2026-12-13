// Prefer an explicit choice, then the first supported browser language.
const params = new URLSearchParams(location.search)
const key = 'sunflow-light.language'
const supported = code => ['en','pt'].includes(code)
let saved
try { saved = localStorage.getItem(key) } catch {}
const requested = params.get('lang')
const browser = (navigator.languages?.length ? navigator.languages : [navigator.language])
  .map(code => code.toLowerCase().split('-')[0]).find(supported)
const language = supported(requested) ? requested : supported(saved) ? saved : browser || 'en'
export const locale = language === 'pt' ? 'pt-BR' : 'en'
export const text = (en,pt) => language === 'pt' ? pt : en
document.documentElement.lang = locale
if (language === 'pt') {
  for (const el of document.querySelectorAll('[data-pt]')) el.textContent = el.dataset.pt
  for (const attr of ['title','aria-label']) {
    for (const el of document.querySelectorAll('[data-pt-'+attr+']')) {
      el.setAttribute(attr, el.getAttribute('data-pt-'+attr))
    }
  }
}
const menu = document.getElementById('language')
menu.value = language
menu.onchange = () => {
  try { localStorage.setItem(key,menu.value) } catch {}
  const url = new URL(location.href)
  url.searchParams.set('lang',menu.value)
  location.replace(url)
}
if (supported(requested)) {
  for (const link of document.querySelectorAll('header a[href]')) {
    const url = new URL(link.href)
    if (url.origin !== location.origin) continue
    url.searchParams.set('lang',language)
    link.href = url.href
  }
}
