<script setup lang="ts">
/** « Le grand vote » : deux camps, 24 heures, puis la vérité. */
import type { Choix, VoteFactcheck } from '~/composables/useAfrofactcheck'

const { t } = useI18n()
const api = useAfrofactcheck()
const { route, image, credit, aller } = useEcranFactcheck()
const { ouvrirFiche, exigerCompte } = useContexteFactcheck()
const vote = shallowRef<VoteFactcheck | null>(null)
const etat = ref<'charge' | 'pret' | 'vide'>('charge')
const erreur = ref('')
const envoi = ref(false)
const vus: string[] = []

async function charger(sujet?: string | null) {
  etat.value = 'charge'
  erreur.value = ''
  try {
    vote.value = await api.vote(sujet, sujet ? [] : vus).catch(e => sujet ? api.vote(null, vus) : Promise.reject(e))
    if (vote.value) vus.push(vote.value.sujet.id)
    etat.value = vote.value ? 'pret' : 'vide'
  }
  catch (e) { vote.value = null; erreur.value = messageErreur(e, t('factcheck.commun.erreur')); etat.value = 'vide' }
}
onMounted(() => charger(typeof route.query.sujet === 'string' ? route.query.sujet : null))

const s = computed(() => vote.value!.sujet)
const img = computed(() => image(s.value, vote.value?.verite))
const total = computed(() => (vote.value?.vrai ?? 0) + (vote.value?.faux ?? 0))
const partVrai = computed(() => total.value ? Math.round(100 * (vote.value!.vrai ?? 0) / total.value) : 50)
/** Le camp minoritaire reste lisible : jamais moins de 18 % de la largeur. */
const largeur = computed(() => vote.value?.etat === 'fin' ? Math.min(82, Math.max(18, partVrai.value)) : 50)
const horloge = computed(() => {
  if (vote.value?.etat === 'fin') return t('factcheck.vote.termine')
  const f = vote.value?.ferme_le
  if (!f) return t('factcheck.vote.ouvert')
  const h = Math.max(1, Math.ceil((new Date(f).getTime() - Date.now()) / 3_600_000))
  return t('factcheck.vote.reste', { n: h }, h)
})
const bloque = computed(() => vote.value?.etat !== 'avant' || envoi.value)

async function voter(choix: Choix) {
  if (bloque.value || !exigerCompte()) return
  envoi.value = true
  erreur.value = ''
  try { vote.value = await api.voter(s.value.id, choix) }
  catch (e) { erreur.value = messageErreur(e, t('factcheck.commun.erreur')) }
  finally { envoi.value = false }
}
const suivant = () => route.query.sujet ? aller({ sujet: null }, true).then(() => charger()) : charger()
const site = (useRuntimeConfig().public.siteUrl as string) || 'https://www.africans-world.org'
const lien = computed(() => `${site}${URL_FACTCHECK}?vue=jeu&jeu=vote&sujet=${s.value.id}`)
</script>

<template>
  <div v-if="etat === 'charge'" class="h-[640px] animate-pulse bg-af-bordure" role="status"><span class="sr-only">{{ $t('commun.etats.chargement') }}</span></div>
  <section v-else-if="etat === 'vide' || !vote" class="grid min-h-[480px] place-items-center px-4 text-center">
    <div class="max-w-[560px] rounded-lg border border-af-bordure bg-af-surface p-8">
      <h2 class="text-[26px]/[1.2]">{{ erreur || $t('factcheck.vote.aucun') }}</h2>
      <p v-if="!erreur" class="mt-2 text-[17px]">{{ $t('factcheck.vote.aucun_aide') }}</p>
      <FactcheckBouton ton="plein" class="mt-5" @click="aller({ vue: 'jeu', jeu: 'pagne', sujet: null })">{{ $t('factcheck.vote.jouer_pagne') }}</FactcheckBouton>
    </div>
  </section>
  <section v-else class="relative grid min-h-[680px] overflow-hidden md:min-h-[720px]" :aria-label="$t('factcheck.jeux.vote.nom')">
    <button type="button" class="camp left-0 justify-start bg-af-vert" :style="{ width: `${largeur}%` }" :disabled="bloque" :aria-label="$t('factcheck.vote.voter_vrai')" @click="voter('vrai')">
      <span>{{ vote.etat === 'fin' ? `${partVrai} %` : $t('factcheck.verdict.vrai') }}</span>
    </button>
    <button type="button" class="camp right-0 justify-end bg-af-tampon" :style="{ width: `${100 - largeur}%` }" :disabled="bloque" :aria-label="$t('factcheck.vote.voter_faux')" @click="voter('faux')">
      <span>{{ vote.etat === 'fin' ? `${100 - partVrai} %` : $t('factcheck.verdict.faux') }}</span>
    </button>

    <div class="relative m-auto mb-28 flex w-[min(100%-24px,560px)] flex-col gap-3.5 rounded-lg bg-af-surface p-3.5 pb-6 text-center max-md:mt-5">
      <div class="relative h-[190px] md:h-[230px]">
        <img :src="img.src" :alt="img.alt" class="size-full rounded object-cover">
        <span class="absolute start-3 top-3 rounded-lg bg-af-or px-3 py-1 font-(family-name:--font-af-titre) text-[18px]"><font-awesome-icon icon="fa-solid fa-clock" class="me-2 text-[15px]" />{{ horloge }}</span>
        <FactcheckTampon v-if="vote.verite" :verdict="vote.verite.verdict" class="absolute end-4 bottom-4" />
      </div>
      <h2 class="px-2 text-[24px]/[1.2] text-balance md:text-[31px]/[1.18]"><bdi>{{ s.phrase }}</bdi></h2>
      <p v-if="s.auteur" class="text-[15px] text-af-atone">{{ $t('factcheck.vote.lance_par', { nom: s.auteur }) }}</p>
      <template v-if="vote.etat === 'avant'">
        <p class="text-[17px] font-bold text-af-chocolat">{{ $t('factcheck.vote.touchez') }}</p>
        <FactcheckVraiFaux class="px-2" :bloque="bloque" @choisir="voter" />
        <p class="px-2 text-[16px]">{{ $t('factcheck.vote.cachee') }}</p>
      </template>
      <template v-else-if="vote.etat === 'pendant'">
        <p class="px-2 text-[17px]/[1.45]" aria-live="polite"><strong>{{ vote.choix ? $t(`factcheck.vote.vote_${vote.choix}`) : $t('factcheck.vote.votre_sujet') }}</strong> {{ $t('factcheck.vote.attente') }}</p>
        <div class="flex flex-wrap justify-center gap-2.5 px-2">
          <FactcheckBouton ton="plein" @click="suivant">{{ $t('factcheck.vote.autre') }}</FactcheckBouton>
          <FactcheckPartager :libelle="$t('factcheck.vote.inviter')" :texte="$t('factcheck.vote.message', { phrase: s.phrase })" :url="lien" />
        </div>
      </template>
      <template v-else>
        <p class="px-2 text-[17px]/[1.45]" aria-live="polite"><strong v-if="vote.trompes != null && total">{{ $t('factcheck.vote.trompes', { n: Math.round(100 * vote.trompes / total) }) }}</strong> <bdi>{{ vote.verite?.reponse }}</bdi></p>
        <p class="text-[15px] text-af-atone">{{ $t('factcheck.vote.votants', { n: total }, total) }}</p>
        <div class="flex flex-wrap justify-center gap-2.5 px-2">
          <FactcheckBouton ton="plein" @click="suivant">{{ $t('factcheck.vote.autre') }}</FactcheckBouton>
          <FactcheckBouton @click="ouvrirFiche(s, vote.verite)">{{ $t('factcheck.commun.preuve') }}</FactcheckBouton>
        </div>
      </template>
      <p v-if="erreur" class="text-[15px] font-semibold text-af-faux" role="alert">{{ erreur }}</p>
      <p class="text-[13px]/[1.35] text-af-atone">{{ credit(img) }}</p>
    </div>
  </section>
  <FactcheckReactions v-if="vote?.etat === 'fin' && etat === 'pret'" :key="vote.sujet.id" :sujet="vote.sujet.id" class="border-t border-af-bordure bg-af-surface py-4" />
</template>

<style scoped>
.camp { position: absolute; top: 0; bottom: 0; display: flex; align-items: flex-end; color: var(--color-af-surface); transition: width 1.1s cubic-bezier(.7, 0, .2, 1), filter .2s; }
.camp:enabled:hover { filter: brightness(1.12); }
.camp span { padding: 0 24px 20px; font: 400 clamp(42px, 9vw, 124px)/1 var(--font-af-titre); white-space: nowrap; }
@media (prefers-reduced-motion: reduce) { .camp { transition: none; } }
</style>
