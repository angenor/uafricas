<script setup lang="ts">
/**
 * « Avant de lancer une étude » : choisir un projet et un pays, lire les études
 * des voisins, cocher ce qui sert, écrire à ceux qui préparent la même.
 */
import type { AnnonceLibrafrica, EtudeLibrafrica } from '~/composables/useProjetsLibrafrica'

const { t } = useI18n()
const route = useRoute()
const PAGE = '/bibliotheque/numerique'
const { lien, nomPays, nomType, lieuCourt, ce } = useLibrafrica()
const { lireProjets, joindre, ecrireAuteur } = useProjetsLibrafrica()
const { retirerGeste, signalerGeste } = useVieLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const { formaterDate } = useFormatLocale()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()

const projet = computed(() => PROJETS_LIBRAFRICA.find(k => k === route.query.projet) ?? '')
const pays = computed({
  get: () => (typeof route.query.chez === 'string' && /^[a-z]{2}$/i.test(route.query.chez) ? route.query.chez.toUpperCase() : ''),
  set: (code: string) => { navigateTo({ path: PAGE, query: { ...route.query, chez: code || undefined } }, { replace: true }) },
})
const { data, refresh } = useAsyncData('librafrica-projets', () => lireProjets(projet.value), { watch: [projet] })
useRelireConnecte(refresh)
const vers = (k: string) => ({ path: PAGE, query: { vue: 'projets', projet: k, chez: pays.value || undefined } })

/** Le pays choisi d'abord, puis les plus proches ; sans pays, les plus récentes. */
const etudes = computed(() => {
  const ici = (c: string) => AFRIQUE_LIBRAFRICA[c.toLowerCase()] ?? AMERIQUES_LIBRAFRICA[c.toLowerCase()]
  const chez = ici(pays.value)
  const loin = (e: EtudeLibrafrica) => {
    if (e.territoires.includes(pays.value)) return -1
    const la = e.carte_x != null && e.carte_y != null ? [e.carte_x, e.carte_y] as const : ici(e.territoires[0] ?? '')
    return chez && la ? Math.hypot(la[0] - chez[0], la[1] - chez[1]) : 1e6
  }
  return [...(data.value?.etudes ?? [])].sort((a, b) => (pays.value ? loin(a) - loin(b) : 0) || (b.annee ?? 0) - (a.annee ?? 0))
})
const noms = computed(() => [...new Set(etudes.value.flatMap(e => e.chiffres.map(c => c.nom)))])
const valeur = (e: EtudeLibrafrica, nom: string) => e.chiffres.find(c => c.nom === nom)?.valeur
const conseils = computed(() => [...new Set(etudes.value.flatMap(e => e.conseils))].slice(0, 6))
const lieu = (e: EtudeLibrafrica) => e.lieu ?? nomPays(e.territoires[0] ?? '')

// ─── Le cahier ──────────────────────────────────────────────────────────────
const { cahier, garder, basculer } = useCahierLibrafrica(projet)
const aCocher = computed(() => etudes.value.some(e => e.a_reprendre.length || e.a_refaire.length))
const toutPrendre = () => garder({ reprendre: [...new Set([...cahier.value.reprendre, ...etudes.value.flatMap(e => e.a_reprendre)])], refaire: [...new Set([...cahier.value.refaire, ...etudes.value.flatMap(e => e.a_refaire)])] })

// ─── Se parler ──────────────────────────────────────────────────────────────
const message = ref('')
const erreur = ref('')
const enCours = ref(false)
watch(projet, () => { message.value = ''; erreur.value = '' })
const connecte = () => { if (!userStore.isAuthenticated) redirigerVersConnexion(); return userStore.isAuthenticated }
async function faire(geste: () => Promise<unknown>, dit: string) {
  if (!connecte()) return
  erreur.value = message.value = ''
  enCours.value = true
  try { await geste(); message.value = t(dit); await refresh(); return true }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const agir = (a: AnnonceLibrafrica) => (a.mienne ? faire(() => retirerGeste('annonce', a.id), 'librafrica.projets.retiree') : faire(() => signalerGeste('annonce', a.id), 'librafrica.questions.signalee'))
const parleA = shallowRef<EtudeLibrafrica | null>(null)
const mot = ref('')
const ouvrirMot = (e: EtudeLibrafrica) => { if (connecte()) { mot.value = ''; erreur.value = ''; parleA.value = e } }
const envoyer = async () => { if (parleA.value && await faire(() => ecrireAuteur(parleA.value!.id, mot.value), 'librafrica.projets.parti')) parleA.value = null }
const annonce = ref(false)
const demande = ref(false)
const ouvrir = (quoi: 'annonce' | 'demande') => { if (connecte()) (quoi === 'annonce' ? annonce : demande).value = true }
const moisDit = (m: string) => formaterDate(`${m}-15`, { month: 'long', year: 'numeric' })

useHead({ title: () => `${projet.value ? t(`librafrica.projets.nom.${projet.value}`) : t('librafrica.projets.titre')} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.projets.texte') })
const ETAPES = [['feuille', 'choisir'], ['forme-epub', 'lire'], ['forme-pdf', 'composer'], ['questions', 'ecrire']] as const
const H3 = 'mb-3.5 font-(family-name:--font-af-titre) text-[27px] leading-tight text-af-chocolat-fonce'
const LIEN = 'min-h-11 font-semibold text-af-chocolat underline underline-offset-3 hover:text-af-chocolat-fonce disabled:opacity-60'
const PUCE = 'relative min-h-11 rounded-lg border py-2 ps-[38px] pe-3.5 text-start leading-tight before:absolute before:start-[13px] before:top-1/2 before:-translate-y-1/2 before:text-[22px] before:leading-none before:font-semibold before:content-["+"] aria-pressed:border-solid aria-pressed:text-af-surface aria-pressed:before:text-[18px] aria-pressed:before:text-af-surface aria-pressed:before:content-["✓"]'
const COULEURS = {
  reprendre: 'border-dashed border-af-vert/50 bg-af-vert/5 before:text-af-vert hover:border-af-vert aria-pressed:border-af-vert aria-pressed:bg-af-vert',
  refaire: 'border-dashed border-af-or bg-af-sable before:text-af-chocolat hover:border-af-chocolat aria-pressed:border-af-chocolat aria-pressed:bg-af-chocolat',
} as const
</script>

<template>
  <div class="pb-14 md:pb-[70px]">
    <header class="bg-af-chocolat text-af-surface">
      <div class="mx-auto max-w-[1160px] px-4 pt-7 pb-20 md:px-6 md:pt-[42px] md:pb-[126px]">
        <h1 class="font-(family-name:--font-af-titre) text-[clamp(34px,5vw,64px)] leading-[1.1]">{{ t('librafrica.projets.titre') }}</h1>
        <p class="mt-2 text-[19px] md:text-[21px]">{{ t('librafrica.projets.texte') }}</p>
      </div>
    </header>
    <div class="mx-auto max-w-[1160px] px-4 md:px-6">
      <nav class="-mt-14 grid grid-cols-2 gap-3.5 sm:grid-cols-3 md:-mt-[46px] lg:grid-cols-6" :aria-label="t('librafrica.projets.que')">
        <NuxtLink v-for="k in PROJETS_LIBRAFRICA" :key="k" :to="vers(k)" :aria-current="k === projet ? 'true' : undefined" class="flex flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface text-center hover:border-af-chocolat aria-[current]:border-af-or aria-[current]:bg-af-or">
          <img :src="`/librafrica/scenes/projet-${k}.svg`" alt="" width="200" height="118" class="block aspect-[200/118] w-full object-cover">
          <span class="flex flex-1 flex-col items-center justify-between gap-2 px-2 pt-3 pb-4">
            <b class="grid flex-1 place-items-center font-(family-name:--font-af-titre) text-[20px] leading-[1.15] font-normal text-af-chocolat-fonce">{{ t(`librafrica.projets.nom.${k}`) }}</b>
            <small class="min-h-7 text-[15px] leading-7" :class="data?.comptes[k] ? 'rounded-full bg-[#e6f0e0] px-3 font-semibold text-af-vert' : k === projet ? 'text-af-encre' : 'text-af-atone'">{{ t('librafrica.projets.etudes', { n: data?.comptes[k] ?? 0 }, data?.comptes[k] ?? 0) }}</small>
          </span>
        </NuxtLink>
      </nav>

      <template v-if="!projet">
        <h2 class="mt-10 mb-5 font-(family-name:--font-af-titre) text-[30px] leading-tight text-af-chocolat-fonce md:text-[32px]">{{ t('librafrica.projets.ici') }}</h2>
        <ol class="grid gap-[18px] sm:grid-cols-2 lg:grid-cols-4">
          <li v-for="([icone, k], i) in ETAPES" :key="k" class="rounded-lg border border-af-bordure bg-af-surface p-6 text-[18px] leading-[1.4]"><i class="mb-3 grid size-[70px] place-items-center rounded-full bg-af-sable text-af-chocolat"><LibrafricaIcone :nom="icone" class="size-9" /></i><b class="mb-1 block font-(family-name:--font-af-titre) text-[25px] leading-tight font-normal text-af-chocolat-fonce">{{ i + 1 }}. {{ t(`librafrica.projets.etape.${k}`) }}</b>{{ t(`librafrica.projets.etape.${k}_texte`) }}</li>
        </ol>
      </template>

      <div v-else class="mt-10 grid grid-cols-[minmax(0,1fr)] items-start gap-9 lg:grid-cols-[minmax(0,1fr)_330px]">
        <div>
          <div class="flex flex-wrap items-end justify-between gap-5 border-b-3 border-af-chocolat pb-4">
            <h2 class="font-(family-name:--font-af-titre) text-[33px] leading-tight text-af-chocolat-fonce md:text-[42px]">{{ t(`librafrica.projets.nom.${projet}`) }}</h2>
            <div class="w-full sm:w-[270px]"><span class="mb-1.5 block font-(family-name:--font-af-titre) text-[21px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.projets.ou') }}</span><LibrafricaChoixPays v-model="pays" class="rounded-lg border border-af-atone-2 [&>button]:bg-af-surface" /></div>
          </div>
          <div aria-live="polite"><p v-if="message" class="mt-5 rounded-lg bg-af-surface px-4 py-3 font-semibold text-af-vert">{{ message }}</p><p v-if="erreur && !parleA" class="mt-5 rounded-lg bg-af-surface px-4 py-3 font-semibold text-af-faux">{{ erreur }}</p></div>

          <template v-if="etudes.length">
            <section class="mt-8">
              <h3 :class="H3">{{ t('librafrica.projets.deja', etudes.length) }}</h3>
              <article v-for="e in etudes" :key="e.id" class="mb-3.5 grid gap-x-6 gap-y-5 rounded-lg border border-af-bordure bg-af-surface p-[22px] md:grid-cols-[150px_minmax(0,1fr)]">
                <NuxtLink :to="lien(e)" class="block w-[120px] self-start md:w-full" :aria-label="e.titre_court ?? e.titre"><LibrafricaCouverture :titre="e" /></NuxtLink>
                <div class="min-w-0 wrap-anywhere">
                  <h4 class="font-(family-name:--font-af-titre) text-[27px] leading-tight text-af-chocolat-fonce">{{ e.titre_court ?? e.titre }}</h4>
                  <p>{{ [e.commandee_par ?? e.auteurs, e.annee].filter(Boolean).join(', ') }} <span v-if="pays && e.territoires.includes(pays)" class="ms-1 inline-block rounded bg-af-sable px-2 text-[15px] font-semibold text-af-chocolat-fonce">{{ t('librafrica.projets.votre_pays') }}</span></p>
                  <template v-for="[k, l] in ([['reprendre', e.a_reprendre], ['refaire', e.a_refaire]] as const)" :key="k">
                    <template v-if="l.length">
                      <b class="mt-3.5 mb-2 block font-semibold" :class="k === 'reprendre' ? 'text-af-vert' : 'text-af-chocolat-fonce'">{{ t(`librafrica.projets.a_${k}`) }}</b>
                      <div class="flex flex-wrap gap-2"><button v-for="x in l" :key="x" type="button" :class="[PUCE, COULEURS[k]]" :aria-pressed="cahier[k].includes(x)" @click="basculer(k, x)">{{ x }}</button></div>
                    </template>
                  </template>
                  <div class="mt-4 flex flex-wrap items-center gap-x-5"><NuxtLink :to="lien(e)" class="inline-flex items-center" :class="LIEN">{{ t('librafrica.projets.lire', { ce: ce(e) }) }}</NuxtLink><button v-if="e.joignable" type="button" :class="LIEN" @click="ouvrirMot(e)">{{ t('librafrica.projets.parler') }}</button></div>
                </div>
              </article>
            </section>

            <section v-if="noms.length && etudes.length > 1" class="mt-8">
              <h3 :class="H3">{{ t('librafrica.projets.chiffres') }}</h3>
              <div class="overflow-x-auto rounded-lg border border-af-bordure bg-af-surface" tabindex="0" role="region" :aria-label="t('librafrica.projets.chiffres')">
                <table class="w-full border-collapse text-start">
                  <thead><tr class="bg-af-chocolat-fonce text-af-surface"><td /><th v-for="e in etudes" :key="e.id" scope="col" class="px-[11px] py-3 text-start font-(family-name:--font-af-titre) text-[22px] leading-tight font-normal md:px-[18px]">{{ lieu(e) }}<small class="block font-af text-[15px]">{{ e.annee }}</small></th></tr></thead>
                  <tbody><tr v-for="n in noms" :key="n" class="border-af-bordure not-first:border-t"><th scope="row" class="px-[11px] py-3 text-start font-normal text-af-atone md:px-[18px]">{{ n }}</th><td v-for="e in etudes" :key="e.id" class="px-[11px] py-3 md:px-[18px]" :class="valeur(e, n) ? 'font-semibold' : 'text-af-atone'">{{ valeur(e, n) ?? t('librafrica.projets.non_indique') }}</td></tr></tbody>
                </table>
              </div>
            </section>

            <section v-if="conseils.length" class="mt-8">
              <h3 :class="H3">{{ t('librafrica.projets.oublier') }}</h3>
              <ul class="grid gap-3 md:grid-cols-2"><li v-for="x in conseils" :key="x" class="rounded-lg bg-af-sable px-[18px] py-4 text-[18px] leading-[1.4]">{{ x }}</li></ul>
            </section>
          </template>
          <section v-else-if="data" class="mt-8 rounded-lg border border-af-bordure bg-af-surface px-5 py-6 md:px-[26px]">
            <h3 class="font-(family-name:--font-af-titre) text-[27px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.projets.aucune') }}</h3>
            <p class="mt-2">{{ t('librafrica.projets.aucune_texte') }}</p>
            <div class="mt-5 flex flex-wrap gap-3"><button type="button" :class="BOUTON_PLEIN_LIBRAFRICA" @click="ouvrir('demande')">{{ t('librafrica.projets.demander') }}</button><NuxtLink :to="{ path: PAGE, query: { vue: 'partager', type: 'faisabilite', pays: pays || undefined } }" :class="BOUTON_LIBRAFRICA">{{ t('librafrica.projets.en_avons') }}</NuxtLink></div>
          </section>

          <section class="mt-8 rounded-lg bg-[#e6f0e0] p-5 md:p-7">
            <h3 class="font-(family-name:--font-af-titre) text-[27px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.projets.qui') }}</h3>
            <p class="mt-2 max-w-[38em]">{{ t('librafrica.projets.qui_texte') }}</p>
            <template v-if="data?.annonces.length">
              <h4 class="mt-5 font-(family-name:--font-af-titre) text-[23px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.projets.annonces') }}</h4>
              <ul class="mt-3 grid gap-2">
                <li v-for="a in data.annonces" :key="a.id" class="flex flex-wrap items-center gap-x-4 gap-y-3 rounded-lg bg-af-surface px-4 py-3">
                  <LibrafricaSilhouette :code="a.pays" class="size-[46px] shrink-0 text-af-chocolat" />
                  <span class="min-w-0 flex-1 basis-[180px] wrap-anywhere"><b class="block font-semibold">{{ a.qui }}</b><small class="block text-[16px] text-af-atone">{{ [nomPays(a.pays), ...a.associes.map(nomPays)].join(', ') }} · {{ moisDit(a.mois) }}</small></span>
                  <button v-if="!a.mienne" type="button" :class="BOUTON_LIBRAFRICA" :disabled="enCours || a.demandee" @click="faire(() => joindre(a.id), 'librafrica.projets.partie')">{{ t(a.demandee ? 'librafrica.projets.demandee' : 'librafrica.projets.contact') }}</button>
                  <button type="button" :class="LIEN" :disabled="enCours" @click="agir(a)">{{ t(a.mienne ? 'librafrica.questions.retirer' : 'librafrica.questions.signaler') }}</button>
                </li>
              </ul>
            </template>
            <button type="button" class="mt-[18px]" :class="BOUTON_PLEIN_LIBRAFRICA" @click="ouvrir('annonce')">{{ t('librafrica.projets.annoncer') }}</button>
          </section>

          <section v-if="data?.recherches.length" class="mt-8">
            <h3 :class="H3">{{ t('librafrica.projets.recherches') }}</h3>
            <div class="grid gap-3 md:grid-cols-2"><LibrafricaPetit v-for="c in data.recherches" :key="c.ref" :titre="c" :texte="`${nomType(c)}, ${lieuCourt(c)}`" /></div>
          </section>
        </div>

        <aside class="rounded-lg border-2 border-af-chocolat bg-af-surface p-[22px] lg:sticky lg:top-[calc(var(--spacing-af-barre)+94px)]" :aria-label="t('librafrica.projets.cahier')">
          <h2 class="max-w-[8em] font-(family-name:--font-af-titre) text-[27px] leading-[1.1] text-af-chocolat-fonce">{{ t('librafrica.projets.cahier') }}</h2>
          <p class="mt-1 mb-3.5 text-af-atone">{{ [t(`librafrica.projets.nom.${projet}`), pays && nomPays(pays)].filter(Boolean).join(', ') }}</p>
          <div v-if="cahier.reprendre.length || cahier.refaire.length" class="wrap-anywhere">
            <template v-for="k in (['reprendre', 'refaire'] as const)" :key="k">
              <template v-if="cahier[k].length"><b class="font-semibold" :class="k === 'reprendre' ? 'text-af-vert' : 'text-af-chocolat-fonce'">{{ t(`librafrica.projets.on_${k === 'reprendre' ? 'reprend' : 'refait'}`) }}</b><ul class="mt-1 mb-3.5 list-disc space-y-1 ps-5 leading-[1.35]"><li v-for="x in cahier[k]" :key="x">{{ x }}</li></ul></template>
            </template>
            <NuxtLink :to="{ path: PAGE, query: { vue: 'cahier', projet, chez: pays || undefined } }" class="w-full" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.projets.voir') }}</NuxtLink>
          </div>
          <div v-else class="grid justify-items-center gap-3 rounded-lg border-2 border-dashed border-af-atone-2 px-4 py-[22px] text-center text-af-atone"><LibrafricaIcone nom="cahier" class="size-10 text-af-chocolat" /><p>{{ t('librafrica.projets.vide') }}</p></div>
          <button v-if="aCocher" type="button" class="mt-2 w-full" :class="BOUTON_LIBRAFRICA" @click="toutPrendre">{{ t('librafrica.projets.tout') }}</button>
        </aside>
      </div>
    </div>

    <AfricansModale :model-value="!!parleA" :titre="t('librafrica.projets.parler_titre')" ton="chocolat" @update:model-value="parleA = null">
      <form v-if="parleA" novalidate @submit.prevent="envoyer">
        <p class="mb-4 wrap-anywhere">{{ parleA.commandee_par ?? parleA.auteurs }}</p>
        <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.projets.question') }}<textarea v-model="mot" rows="4" maxlength="1000" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.projets.question_place')" /></label>
        <p class="mt-3 text-af-atone">{{ t('librafrica.projets.messagerie') }}</p>
        <p v-if="erreur" role="alert" class="mt-3 font-semibold text-af-faux">{{ erreur }}</p>
        <button class="mt-5" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('commun.actions.envoyer') }}</button>
      </form>
    </AfricansModale>
    <AfricansModale v-model="annonce" :titre="t('librafrica.projets.annoncer')" ton="chocolat"><LibrafricaAnnoncer v-if="annonce" :projet="projet" :pays="pays" @faite="annonce = false; message = t('librafrica.projets.annoncee'); refresh()" /></AfricansModale>
    <LibrafricaPoserQuestion v-model="demande" :pays="pays" :texte="projet ? t('librafrica.projets.question_voisins', { projet: t(`librafrica.projets.nom.${projet}`) }) : ''" @posee="demande = false; message = t('librafrica.projets.question_posee')" />
  </div>
</template>
