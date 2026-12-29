<script setup lang="ts">
/** « Trouver mon sujet » : croiser un pays et un domaine, voir ce qui manque, le réserver un an. */
import type { TerrainLibrafrica } from '~/composables/useQuestionsLibrafrica'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()
const { initAuth, redirigerVersConnexion } = useAuth()
const { formaterDate } = useFormatLocale()
const { classement, nommer, nomPays, lien } = useLibrafrica()
const { chargerTerrain, reserver, rendre } = useQuestionsLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const lu = (c: string) => (typeof route.query[c] === 'string' ? route.query[c] as string : '')
const poser = (v: Record<string, string>) => router.replace({ path: route.path, query: { vue: 'sujet', pays: pays.value, domaine: domaine.value, ...v } })
const pays = computed({ get: () => (/^[a-z]{2}$/i.test(lu('pays')) ? lu('pays').toUpperCase() : 'SN'), set: v => void poser({ pays: v || 'SN' }) })
const domaine = computed({ get: () => lu('domaine') || 'num', set: v => void poser({ domaine: v }) })
const { data: ici, error, refresh } = useAsyncData<TerrainLibrafrica>('librafrica-terrain', () => chargerTerrain(pays.value, domaine.value), { watch: [pays, domaine] })
onMounted(async () => { await initAuth(); if (userStore.isAuthenticated) await refresh() })

const message = ref('')
const erreur = ref('')
const enCours = ref(false)
watch([pays, domaine], () => { message.value = erreur.value = '' })
async function faire(action: () => Promise<unknown>, dit: string) {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  message.value = erreur.value = ''
  enCours.value = true
  try { await action(); await refresh(); message.value = t(dit) }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
function hasard() {
  const au = <T>(l: T[]) => l[Math.floor(Math.random() * l.length)]!
  const p = classement.value?.territoires ?? []
  const d = (classement.value?.domaines ?? []).filter(x => x.cle !== 'autre')
  if (p.length && d.length) poser({ pays: au(p).code, domaine: au(d).cle })
}
const CASES = ['chocolat', 'vert', 'orange', 'fonce', 'chocolat', 'chocolat', 'vert', 'orange', 'fonce', '', 'chocolat', 'vert', 'orange', 'fonce', 'chocolat', 'chocolat', 'vert', 'orange'].map((c, i) => ({ c, x: 42 + (i % 6) * 68, y: 20 + Math.floor(i / 6) * 68 }))
const TEINTES: Record<string, string> = { chocolat: 'fill-af-chocolat', vert: 'fill-af-vert', orange: 'fill-af-orange', fonce: 'fill-af-chocolat-fonce' }
useHead({ title: () => `${t('librafrica.sujet.titre')} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.sujet.texte') })
const LIEN = 'font-semibold text-af-chocolat underline underline-offset-4'
</script>

<template>
  <div>
    <header class="bg-af-or text-af-chocolat-fonce">
      <div class="mx-auto grid max-w-[1160px] items-center gap-4 px-4 py-6 md:min-h-[240px] md:grid-cols-[minmax(0,1fr)_440px] md:px-6 md:py-0">
        <div><h1 class="font-(family-name:--font-af-titre) text-[clamp(38px,5vw,58px)] leading-tight">{{ t('librafrica.sujet.titre') }}</h1><p class="mt-2 text-[20px]">{{ t('librafrica.sujet.texte') }}</p></div>
        <svg viewBox="20 8 440 224" class="hidden w-full md:block" aria-hidden="true">
          <template v-for="k in CASES" :key="`${k.x}-${k.y}`"><rect v-if="k.c" :x="k.x" :y="k.y" width="56" height="56" rx="8" :class="TEINTES[k.c]" /><rect v-else :x="k.x" :y="k.y" width="56" height="56" rx="8" class="fill-af-sable stroke-af-chocolat-fonce" stroke-width="5" stroke-dasharray="9 8" /></template>
          <text x="274" y="130" text-anchor="middle" class="fill-af-chocolat-fonce font-(family-name:--font-af-titre) text-[40px]">?</text>
          <path d="M330 158l-26-26 6 38 10-9 12 20 9-5-12-19z" class="fill-af-encre stroke-af-sable" stroke-width="4" stroke-linejoin="round" />
        </svg>
      </div>
    </header>
    <div class="mx-auto max-w-[1160px] px-4 pt-[26px] pb-[70px] md:px-6">
      <ol class="grid rounded-lg bg-af-surface py-2 md:grid-cols-3 md:py-0">
        <li v-for="n in 3" :key="n" class="flex items-center gap-3 border-af-bordure px-4 py-2 leading-tight font-semibold md:px-5 md:py-4 md:not-first:border-s"><i class="grid size-[34px] shrink-0 place-items-center rounded-full bg-af-chocolat font-(family-name:--font-af-titre) text-[19px] font-normal text-af-surface not-italic">{{ n }}</i>{{ t(`librafrica.sujet.pas.${n}`) }}</li>
      </ol>
      <div class="mt-[22px] grid max-w-[720px] gap-[18px] md:grid-cols-2">
        <div><span :class="INTITULE_LIBRAFRICA">{{ t('librafrica.questions.pays') }}</span><LibrafricaChoixPays v-model="pays" obligatoire class="mt-2 rounded-lg border border-af-atone-2 [&>button]:bg-af-surface" /></div>
        <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.sujet.domaine') }}<select v-model="domaine" :class="CHAMP_LIBRAFRICA" class="!min-h-[60px]"><option v-for="d in classement?.domaines" :key="d.cle" :value="d.cle">{{ nommer('domaines', d.cle) }}</option></select></label>
      </div>
      <p v-if="error" role="alert" class="mt-8 font-semibold text-af-faux">{{ t('librafrica.erreur') }} <button type="button" class="ms-2 underline" @click="refresh()">{{ t('commun.actions.reessayer') }}</button></p>
      <section v-else-if="ici" aria-live="polite" class="mt-8 max-w-[720px] rounded-lg bg-af-surface px-4 py-6 text-[18px] md:px-[26px]">
        <p class="font-semibold text-af-chocolat">{{ ici.ici ? t('librafrica.sujet.ici', { n: ici.ici }, ici.ici) : t('librafrica.sujet.libre') }}</p>
        <h2 class="mt-1 mb-2 font-(family-name:--font-af-titre) text-[27px] leading-tight text-af-chocolat-fonce">{{ nommer('domaines', domaine) }}, {{ nomPays(pays) }}</h2>
        <p v-if="ici.question" class="mt-1.5">{{ t('librafrica.sujet.question', { question: ici.question.texte }) }}</p>
        <i18n-t v-if="ici.a_prolonger" keypath="librafrica.sujet.prolonger" tag="p" class="mt-1.5" scope="global"><template #titre><NuxtLink :to="lien(ici.a_prolonger)" :class="LIEN">{{ ici.a_prolonger.titre_court ?? ici.a_prolonger.titre }}</NuxtLink></template></i18n-t>
        <i18n-t v-else-if="ici.ailleurs" keypath="librafrica.sujet.modele" tag="p" class="mt-1.5" scope="global"><template #titre><NuxtLink :to="lien(ici.ailleurs)" :class="LIEN">{{ ici.ailleurs.titre_court ?? ici.ailleurs.titre }}</NuxtLink></template></i18n-t>
        <p v-else class="mt-1.5">{{ t('librafrica.sujet.rien') }}</p>
        <p v-if="ici.autres" class="mt-1.5 text-af-atone">{{ t('librafrica.sujet.autres', { n: ici.autres }, ici.autres) }}</p>
        <p v-if="ici.mien" class="mt-3 font-semibold text-af-vert">{{ t('librafrica.sujet.a_vous', { date: formaterDate(ici.mien.jusqu_au) }) }}</p>
        <p v-if="erreur" role="alert" class="mt-3 font-semibold text-af-faux">{{ erreur }}</p>
        <div class="mt-5 flex flex-wrap gap-3">
          <button v-if="ici.mien" type="button" :class="BOUTON_LIBRAFRICA" :disabled="enCours" @click="faire(() => rendre(ici!.mien!.id), 'librafrica.sujet.rendu')">{{ t('librafrica.sujet.rendre') }}</button>
          <button v-else type="button" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="faire(() => reserver(ici!.question ? { question: ici!.question.id } : { pays, domaine }), 'librafrica.sujet.reserve')">{{ t('librafrica.sujet.reserver') }}</button>
          <button type="button" :class="BOUTON_LIBRAFRICA" @click="hasard">{{ t('librafrica.sujet.hasard') }}</button>
        </div>
        <p v-if="message" role="status" class="mt-4 font-semibold text-af-vert">{{ message }}</p>
      </section>
      <div v-else class="mt-8 h-[210px] max-w-[720px] rounded-lg bg-af-bordure" aria-hidden="true" />
    </div>
  </div>
</template>
