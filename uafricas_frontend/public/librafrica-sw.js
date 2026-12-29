// Librafrica sans connexion. Portée : /bibliotheque/numerique seulement.
// Le réseau passe toujours d'abord : rien d'ancien ne s'affiche en ligne. Sans
// réseau, seule la page des copies gardées s'ouvre. Les copies elles-mêmes sont
// chiffrées, dans IndexedDB : ce relais ne les voit pas.
const RESERVE = 'librafrica-hors-connexion'
const PAGE = '/bibliotheque/numerique?vue=copies'
const FICHIERS = /^\/(_nuxt|_fonts|librafrica)\//

self.addEventListener('install', () => self.skipWaiting())
self.addEventListener('activate', e => e.waitUntil(self.clients.claim()))

async function garder(adresses) {
  const page = await fetch(PAGE, { cache: 'no-store' })
  if (!page.ok || page.redirected) return
  const texte = await page.clone().text()
  const liens = [...texte.matchAll(/(?:src|href)="(\/[^"]+)"/g)].map(m => m[1].replace(/&amp;/g, '&'))
  const voulus = [...new Set([...liens, ...adresses])].filter(a => FICHIERS.test(a))
  const reserve = await caches.open(RESERVE)
  await Promise.all(voulus.map(async (a) => {
    if (a.startsWith('/_nuxt/') && await reserve.match(a)) return // nom haché : jamais périmé
    try { const r = await fetch(a); if (r.ok) await reserve.put(a, r) } catch { /* manquera hors connexion */ }
  }))
  await reserve.put(PAGE, page)
  // Les fichiers d'une version passée s'en vont, une fois la nouvelle complète.
  const vivants = new Set([...voulus, PAGE].map(a => new URL(a, self.location.origin).href))
  for (const r of await reserve.keys()) if (!vivants.has(r.url)) await reserve.delete(r)
}
self.addEventListener('message', (e) => {
  if (e.data?.quoi === 'garder' && Array.isArray(e.data.adresses)) e.waitUntil(garder(e.data.adresses).then(() => e.source?.postMessage({ quoi: 'garde' })))
})

self.addEventListener('fetch', (e) => {
  const { request } = e, url = new URL(request.url)
  if (request.method !== 'GET' || url.origin !== self.location.origin) return
  if (request.mode === 'navigate') {
    if (url.pathname !== '/bibliotheque/numerique') return
    e.respondWith(fetch(request).catch(async () => {
      if (url.searchParams.get('vue') !== 'copies') return Response.redirect(PAGE)
      return (await caches.match(PAGE)) ?? Response.error()
    }))
  }
  else if (FICHIERS.test(url.pathname)) {
    e.respondWith(fetch(request).catch(async () => (await caches.match(url.pathname)) ?? Response.error()))
  }
})
