<script setup lang="ts">
import { portraitAuHasard, type Portrait } from '~/afroconnect/portrait'

/** Trait pour trait : composer un visage, puis s'en servir dans un avis ou garder l'image. */
definePageMeta({ layout: 'afroconnect' })
const { x, dire } = useAfroconnect()
const p = ref<Portrait>({ s: 1, h: 3, t: 0, f: 0, c: 2, m: 1 })
const brouillon = useState<BrouillonAvis | null>('afc_brouillon', () => null)
const utiliser = () => { brouillon.value = { nature: 'recherche', portrait: p.value }; navigateTo('/retrouve-amis/nouveau') }
const cadre = ref<HTMLElement | null>(null)
const image = async (): Promise<File | null> => {
  const svg = cadre.value?.querySelector('svg')?.cloneNode(true) as SVGElement | undefined
  if (!svg) return null
  svg.setAttribute('xmlns', 'http://www.w3.org/2000/svg'); svg.setAttribute('width', '900'); svg.setAttribute('height', '1020')
  const i = new Image()
  i.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(new XMLSerializer().serializeToString(svg))}`
  await i.decode()
  const c = Object.assign(document.createElement('canvas'), { width: 900, height: 1020 })
  c.getContext('2d')!.drawImage(i, 0, 0, 900, 1020)
  const b = await new Promise<Blob | null>(r => c.toBlob(r, 'image/png'))
  return b && new File([b], 'portrait-afroconnect.png', { type: 'image/png' })
}
const partager = async () => {
  const f = await image().catch(() => null)
  if (!f) return dire(x('commun.erreur'), true)
  if (navigator.canShare?.({ files: [f] })) { await navigator.share({ files: [f] }).catch(() => {}); return }
  const u = URL.createObjectURL(f)
  Object.assign(document.createElement('a'), { href: u, download: f.name }).click()
  setTimeout(() => URL.revokeObjectURL(u), 2000)
  dire(x('dessin.enregistre'))
}
onMounted(() => { p.value = portraitAuHasard() })
</script>

<template>
  <AfroconnectActivite cle="dessin" decor="photo">
    <div class="g g73"><div class="c"><h2>{{ x('dessin.que') }}</h2><AfroconnectCompositeur v-model="p" /></div>
      <aside ref="cadre" class="c apercu"><AfroconnectPortrait :dessin="p" :alt="x('dessin.portrait')" /><button type="button" class="b p plein s1" @click="utiliser">{{ x('dessin.utiliser') }}</button><button type="button" class="b plein s1" @click="partager"><MarcheAzmIcone nom="share" />{{ x('avis.partager') }}</button></aside></div>
  </AfroconnectActivite>
</template>
