<script setup lang="ts">
import type { Trou } from './Jarre.vue'
/** La jarre trouée : pour chaque problème, trouver la main (le pays) qui l'a résolu. */
const { t } = useI18n()
const { lien, q, pratiques, parRef, lienFiche, lieuDe, nomPays, router } = useEcranGoodways()
const { noter } = useActivitesGoodways()
const { son, eau } = useSonsGoodways()
const { copie, copier } = useLienGoodways()
const pays = q('pays')
const numero = q('jarre')
const rang = computed(() => Math.min(JARRES.length, Math.max(1, Number(numero.value) || 1)) - 1)

// Jarre d'un pays : deux de ses pratiques au plus, puis celles d'autres pays, toujours les mêmes.
const jeu = computed(() => {
  const jouables = pratiques.value.filter(p => p.origine === 'africans' && jouable(p))
  if (!pays.value) return JARRES[rang.value]!.map(parRef).filter(p => !!p && jouable(p)).map(p => p!)
  const l = jouables.filter(p => p.pays === pays.value).slice(0, 2)
  const k = Math.max(0, PAYS_GOODWAYS.indexOf(pays.value))
  for (let i = 0; l.length < 5 && i < jouables.length * 2; i++) {
    const p = jouables[(k * 5 + i * 7) % jouables.length]!
    if (p.pays !== pays.value && !l.some(x => x.pays === p.pays)) l.push(p)
  }
  return l
})
const bouches = ref<string[]>([])
const trouve = ref<string | null>(null)
const trou = ref(0)
const rates = ref<string[]>([])
watch(jeu, () => { bouches.value = []; trouve.value = null; trou.value = 0; rates.value = [] })

const total = computed(() => jeu.value.length)
const pleine = computed(() => !trouve.value && total.value > 0 && bouches.value.length === total.value)
const actuel = computed(() => (trouve.value ? parRef(trouve.value) : jeu.value[trou.value]) ?? null)
const trous = computed<Trou[]>(() => jeu.value.map((p, i) => {
  const mis = bouches.value.includes(p.ref)
  return {
    etat: mis ? 'plein' : i === trou.value && !trouve.value ? 'vif' : 'coule', drapeau: p.pays,
    dit: mis ? t('goodways.jarre.bouche_par', { pays: nomPays(p.pays) }) : t('goodways.jarre.trou', { probleme: p.fuite }),
  }
}))
const mains = computed(() => {
  const n = total.value
  return n ? [...new Set([0, 1, 2].map(r => (trou.value + [2, 0, 3][(r + trou.value * 2) % 3]!) % n))].map(i => jeu.value[i]!) : []
})
function poser(ref: string) {
  if (ref !== jeu.value[trou.value]?.ref) { if (!rates.value.includes(ref)) rates.value.push(ref); return }
  eau()
  trouve.value = ref
  bouches.value.push(ref)
  rates.value = []
}
function suite() {
  const reste = jeu.value.map((_, i) => (trou.value + 1 + i) % total.value).find(i => !bouches.value.includes(jeu.value[i]!.ref))
  trouve.value = null
  if (reste === undefined) noter('jarre')
  else trou.value = reste
}
const autre = () => router.push(lien('jarre', { jarre: String(pays.value ? 1 : (rang.value + 1) % JARRES.length + 1) }))
const adresse = computed(() => lien('jarre', pays.value ? { pays: pays.value } : { jarre: String(rang.value + 1) }))
</script>

<template>
  <div class="mx-auto max-w-[1280px] px-4 pb-9 md:px-8">
    <GoodwaysRetour :to="lien('accueil')" />
    <section v-if="total" class="relative grid items-center gap-2 rounded-lg border border-af-bordure bg-af-surface px-3.5 pt-3 pb-[18px] md:grid-cols-2 md:gap-11 md:py-[22px] md:ps-[26px] md:pe-10">
      <button type="button" class="absolute start-3.5 top-3.5 z-10 grid size-[46px] place-items-center rounded-lg border border-af-bordure bg-af-surface text-af-chocolat hover:border-af-chocolat" :aria-label="t(son ? 'goodways.commun.couper_son' : 'goodways.commun.mettre_son')" @click="son = !son"><GoodwaysIcone :d="son ? ICONES.son : ICONES.muet" :trait="2" /></button>
      <div class="mx-auto w-full max-w-[300px] md:max-w-[640px]"><GoodwaysJarre :dite="t('goodways.jarre.etat', { n: bouches.length, total }, bouches.length)" :trous="trous" :places="TROUS" :eau="262 - 46 * bouches.length" jouable :fige="!!trouve" @choisir="trou = $event; rates = []" /></div>
      <div class="flex flex-col items-start gap-[9px] md:min-h-[430px] md:justify-center md:gap-3">
        <template v-if="pleine">
          <GoodwaysTampon :mot="t('goodways.commun.bravo')" class="size-[104px]" /><h1 class="text-[22px] leading-[1.14] md:text-4xl">{{ t('goodways.jarre.pleine') }}</h1><p class="text-lg">{{ t('goodways.jarre.benin') }}</p>
          <div class="mt-1.5 flex w-full flex-wrap gap-3"><GoodwaysBouton plein class="w-full !text-lg md:w-auto" @click="autre">{{ t('goodways.jarre.autre') }}</GoodwaysBouton><GoodwaysBouton :to="lien('geste')" class="w-full md:w-auto">{{ t('goodways.agir.geste') }}</GoodwaysBouton><GoodwaysBouton class="w-full md:w-auto" aria-live="polite" @click="copier(adresse)">{{ t(copie ? 'goodways.commun.lien_copie' : 'goodways.jarre.passer') }}</GoodwaysBouton></div>
        </template>
        <template v-else-if="trouve && actuel">
          <p class="font-bold text-af-vert" aria-live="polite">{{ t('goodways.jarre.bouche') }}</p><div class="h-[178px] w-full overflow-hidden rounded-lg"><GoodwaysPhoto :p="actuel" /></div>
          <p class="flex items-center gap-2 font-bold text-af-atone"><GoodwaysDrapeau :iso="actuel.pays" />{{ lieuDe(actuel) }}</p><h1 class="text-[22px] leading-[1.14] md:text-4xl">{{ actuel.titre }}</h1>
          <p v-if="actuel.chiffre" class="font-(family-name:--font-af-titre) text-4xl leading-[1.05] text-af-vert"><bdi dir="ltr">{{ actuel.chiffre }}</bdi></p><p class="text-lg">{{ actuel.legende }}</p>
          <div class="mt-1.5 flex w-full flex-wrap gap-3"><GoodwaysBouton plein class="w-full !text-lg md:w-auto" @click="suite">{{ t(bouches.length === total ? 'goodways.jarre.voir' : 'goodways.jarre.suivant') }}</GoodwaysBouton><GoodwaysBouton :to="lienFiche(actuel)" class="w-full md:w-auto">{{ t('goodways.commun.comment_fait') }}</GoodwaysBouton></div>
        </template>
        <template v-else-if="actuel">
          <p class="font-bold text-af-chocolat">{{ pays ? t('goodways.jarre.compte_pays', { pays: nomPays(pays), n: bouches.length + 1, total }) : t('goodways.jarre.compte', { n: bouches.length + 1, total }) }}</p>
          <h1 class="text-[22px] leading-[1.14] text-balance md:text-4xl">{{ actuel.fuite }}</h1><p class="text-af-corps md:text-lg">{{ t('goodways.jarre.main') }}</p>
          <div class="grid w-full gap-2.5">
            <button v-for="m in mains" :key="m.ref" type="button" class="flex min-h-[60px] w-full items-center gap-3 rounded-lg border-2 border-af-bordure px-3 py-2 text-start leading-tight font-semibold hover:border-af-chocolat hover:bg-af-sable md:min-h-[76px] md:gap-4 md:px-[18px] md:text-lg" :class="rates.includes(m.ref) ? 'bg-af-fond text-af-atone' : 'bg-af-surface'" @click="poser(m.ref)"><GoodwaysDrapeau :iso="m.pays" rond class="!size-[38px] md:!size-[46px]" /><span>{{ m.solution }}</span></button>
          </div>
          <p class="min-h-[26px] font-bold text-af-faux" aria-live="polite">{{ rates.length ? t('goodways.jarre.rate') : '' }}</p>
        </template>
      </div>
    </section>
  </div>
</template>
