<template>
  <!-- « Engager sur le fil » : une question toutes les vingt publications au
       moins. On répond dans la carte ; un mot en retour, puis UN bouton vers
       l'application. -->
  <p v-if="ecartee" class="rounded-lg border border-af-bordure px-5 py-4 text-[15px] text-af-corps" role="status">
    {{ t('accueil.questions.entendu', { nom }) }}
  </p>

  <article v-else ref="racine" class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface" :aria-labelledby="idTitre">
    <!-- ── Illustrer : l'aplat et le dessin de l'application ── -->
    <div v-if="q.format === 'illustrer' && dessin" class="flex flex-col sm:flex-row sm:items-stretch" :style="{ backgroundColor: dessin.fond }">
      <div class="flex min-w-0 flex-1 flex-col items-start justify-center gap-4 p-5 sm:p-7" :class="dessin.nuit ? 'text-white' : 'text-af-encre'">
        <p class="text-[14px] font-semibold">{{ nom }}</p>
        <h2 :id="idTitre" class="text-[26px]/[1.2] sm:text-[30px]/[1.15]" :class="dessin.nuit ? '!text-white' : '!text-af-encre'">{{ q.question }}</h2>
        <NuxtLink :to="q.lien" class="inline-flex min-h-11 items-center rounded px-4 text-[15px] font-semibold transition-colors duration-200" :class="dessin.nuit ? 'bg-af-surface text-af-encre hover:bg-af-fond' : 'bg-af-encre text-af-surface hover:bg-af-chocolat-fonce'" @click="noter('ouvrir')">
          {{ q.bouton }}
        </NuxtLink>
      </div>
      <img :src="`/fil/engager/${dessin.image}.webp`" alt="" width="740" height="750" loading="lazy" class="mx-auto h-auto w-3/5 max-w-60 self-end sm:mx-0 sm:w-[44%] sm:max-w-none">
    </div>

    <template v-else>
      <header class="flex items-center gap-3 px-5 pt-5">
        <img v-if="dessin" :src="`/fil/engager/${dessin.image}.webp`" alt="" width="56" height="56" loading="lazy" class="size-14 shrink-0 rounded object-cover" :style="{ backgroundColor: dessin.fond }">
        <p class="min-w-0 text-[14px]/[1.3]">
          <span class="block font-semibold text-af-encre">{{ q.format === 'profil' ? t('accueil.questions.profil.surtitre') : nom }}</span>
          <span v-if="q.journee" class="block text-af-atone">{{ q.journee }}</span>
        </p>
      </header>

      <div class="px-5 pt-3 pb-5">
        <h2 :id="idTitre" class="text-[21px]/[1.3] text-af-encre sm:text-[23px]/[1.3]">{{ q.format === 'profil' ? t('accueil.questions.profil.titre') : q.question }}</h2>

        <FilProfilQuestions v-if="q.format === 'profil'" class="mt-2" />

        <!-- ── Vérifier : chercher sans quitter le fil ── -->
        <form v-if="q.format === 'verifier' && q.recherche" class="mt-4 flex gap-2" role="search" @submit.prevent="lancerRecherche">
          <label class="sr-only" :for="idChamp">{{ invite }}</label>
          <input :id="idChamp" v-model="terme" type="search" maxlength="80" autocomplete="off" :placeholder="invite" class="min-h-12 min-w-0 flex-1 rounded border border-af-bordure bg-af-fond px-3 text-[16px] text-af-encre placeholder:text-af-atone focus:border-af-chocolat focus:outline-none">
          <button type="submit" class="min-h-12 shrink-0 rounded border border-af-encre px-4 text-[15px] font-semibold text-af-encre transition-colors duration-200 hover:bg-af-fond disabled:opacity-50" :disabled="envoi || terme.trim().length < 2">
            {{ t('accueil.questions.chercher') }}
          </button>
        </form>
        <div v-if="resultat" class="mt-4" role="status">
          <p class="text-[15px] font-semibold text-af-encre">
            {{ !resultat.total ? t('accueil.questions.rien', { terme: cherche }) : q.recherche === 'ecole' ? t('accueil.questions.avis', { n: nombre(resultat.total) }, resultat.total) : t('accueil.questions.trouves', { n: nombre(resultat.total) }, resultat.total) }}
          </p>
          <ul v-if="resultat.trouvailles.length" class="mt-1 divide-y divide-af-bordure">
            <li v-for="x in resultat.trouvailles" :key="x.libelle + x.lien">
              <NuxtLink :to="x.lien" class="block py-2 text-[15px]/[1.4] text-af-chocolat hover:underline" @click="noter('ouvrir')">{{ x.libelle }}</NuxtLink>
            </li>
          </ul>
        </div>

        <!-- ── Répondre d'un geste ── -->
        <ul v-if="boutonsVisibles" class="mt-4 flex flex-col gap-2 sm:flex-row sm:flex-wrap">
          <li v-for="(r, i) in q.reponses" :key="r.choix" class="sm:min-w-40 sm:flex-1">
            <button type="button" class="min-h-12 w-full rounded border-2 border-af-bordure bg-af-surface px-4 py-2 text-[15px]/[1.3] font-semibold text-af-encre transition-colors duration-150 hover:border-af-chocolat disabled:opacity-50" :disabled="envoi" @click="repondre(i)">
              {{ r.choix }}
            </button>
          </li>
        </ul>

        <!-- ── Vote : les voix, une fois la sienne donnée ── -->
        <ul v-if="voix" class="mt-4 flex flex-col gap-3" role="status">
          <li v-for="(r, i) in q.reponses" :key="r.choix">
            <p class="flex justify-between gap-3 text-[15px]/[1.3] text-af-encre">
              <span :class="{ 'font-bold': i === choix }">{{ r.choix }}<span v-if="i === choix" class="sr-only"> ({{ t('accueil.questions.mon_choix') }})</span></span>
              <span class="shrink-0 tabular-nums">{{ t('accueil.questions.voix', { n: nombre(voix[i] ?? 0) }, voix[i] ?? 0) }}</span>
            </p>
            <div class="mt-1 h-2 rounded-sm bg-af-fond" aria-hidden="true">
              <div class="h-full rounded-sm" :class="i === choix ? 'bg-af-chocolat' : 'bg-af-atone-2'" :style="{ width: `${100 * (voix[i] ?? 0) / Math.max(1, totalVoix)}%` }" />
            </div>
          </li>
        </ul>

        <!-- ── Donner un mot : il part dans la fenêtre de publication, relu avant de paraître ── -->
        <form v-if="q.format === 'mot'" class="mt-4" @submit.prevent="ecrire">
          <label class="sr-only" :for="idChamp">{{ t('accueil.questions.votre_mot') }}</label>
          <textarea :id="idChamp" v-model="terme" rows="2" maxlength="400" :placeholder="t('accueil.questions.votre_mot')" class="w-full rounded border border-af-bordure bg-af-fond px-3 py-2.5 text-[16px]/[1.45] text-af-encre placeholder:text-af-atone focus:border-af-chocolat focus:outline-none" />
          <div class="mt-2 flex flex-wrap items-center gap-x-5 gap-y-2">
            <button type="submit" class="min-h-11 rounded bg-af-chocolat px-4 text-[15px] font-semibold text-af-surface transition-colors duration-200 hover:bg-af-chocolat-fonce disabled:opacity-50" :disabled="!terme.trim()">
              {{ t('accueil.questions.publier') }}
            </button>
            <NuxtLink :to="q.lien" class="inline-flex min-h-11 items-center text-[15px] font-semibold text-af-chocolat hover:underline" @click="noter('ouvrir')">{{ q.bouton }}</NuxtLink>
          </div>
        </form>

        <p v-if="erreur" class="mt-3 text-[14px] text-af-faux" role="alert">{{ erreur }}</p>

        <!-- ── Le mot en retour, puis un seul bouton ── -->
        <div v-if="retour !== null" class="mt-4 border-t border-af-bordure pt-4" role="status">
          <p v-if="retour" class="mb-3 text-[17px]/[1.45] text-af-encre">{{ retour }}</p>
          <NuxtLink :to="q.lien" class="inline-flex min-h-11 items-center rounded bg-af-chocolat px-4 text-[15px] font-semibold text-af-surface transition-colors duration-200 hover:bg-af-chocolat-fonce" @click="noter('ouvrir')">
            {{ q.bouton }}
          </NuxtLink>
        </div>
      </div>
    </template>

    <footer v-if="q.format !== 'profil' && userStore.isAuthenticated" class="flex flex-wrap gap-x-5 border-t border-af-bordure px-5 py-1 text-[13px] text-af-atone">
      <button type="button" class="min-h-10 hover:text-af-encre hover:underline" @click="moins">{{ t('accueil.questions.moins') }}</button>
      <button type="button" class="min-h-10 hover:text-af-encre hover:underline" @click="profilOuvert = true">{{ t('accueil.questions.mon_profil') }}</button>
    </footer>

    <AfricansModale v-if="profilOuvert" v-model="profilOuvert" :titre="t('accueil.questions.profil.titre')" ton="chocolat">
      <FilProfilQuestions relire />
    </AfricansModale>
  </article>
</template>

<script setup lang="ts">
import type { TrouvaillesQuestion } from '~/composables/useQuestionsFil'
import { MODULES_AFRICANS } from '~/utils/navigation-modules'
import { cherchePays, DESSINS_QUESTION, type QuestionFil } from '~/utils/questionsFil'

const props = defineProps<{ q: QuestionFil }>()
const emit = defineEmits<{ ecrire: [texte: string] }>()

const { t } = useI18n()
const { localeIntl } = useFormatLocale()
const userStore = useUserStore()
const { geste, chercher } = useQuestionsFil()
const idTitre = useId()
const idChamp = useId()

const dessin = computed(() => DESSINS_QUESTION[props.q.application])
// Diapertise et Sabbafrica se présentent ensemble sous le nom de leur page.
const nom = computed(() => {
  if (props.q.application === 'diapertise') return 'Afrodiapertise'
  const app = MODULES_AFRICANS.flatMap(m => m.items).find(i => i.id === props.q.application)
  return app ? t(`${app.cle}.label`) : ''
})
const nombre = (n: number) => n.toLocaleString(localeIntl.value)

const envoi = ref(false)
const erreur = ref('')
const choix = ref<number | null>(null)
const terme = ref('')
const cherche = ref('')
const resultat = ref<TrouvaillesQuestion | null>(null)
const voix = ref<number[] | null>(null)
const ecartee = ref(false)
const profilOuvert = ref(false)

const invite = computed(() => t(cherchePays(props.q.recherche) ? 'accueil.questions.un_pays' : 'accueil.questions.un_mot'))
const totalVoix = computed(() => (voix.value ?? []).reduce((a, b) => a + b, 0))
/** « Que produit votre pays ? » : on voit la réponse, puis on dit si on avait raison. */
const montre = computed(() => props.q.recherche === 'production')
const boutonsVisibles = computed(() => {
  if (choix.value !== null || !props.q.reponses?.length) return false
  if (props.q.format !== 'verifier' || !props.q.recherche) return true
  return montre.value && !!resultat.value?.total
})
/** `null` : pas encore répondu. Vide : le bouton seul (après un vote). */
const retour = computed<string | null>(() => {
  if (choix.value !== null) return props.q.reponses[choix.value]?.mot ?? ''
  if (resultat.value && !montre.value) return props.q.reponses[resultat.value.total ? 0 : 1]?.mot ?? ''
  return resultat.value && !resultat.value.total ? '' : null
})

// Une mesure perdue ne regarde pas le lecteur : elle ne s'affiche jamais.
const noter = (g: 'vue' | 'reponse' | 'ouvrir') => { geste(props.q.cle, g).catch(() => {}) }

async function repondre(i: number) {
  if (props.q.format !== 'voter') {
    choix.value = i
    return noter('reponse')
  }
  envoi.value = true
  erreur.value = ''
  try {
    voix.value = (await geste(props.q.cle, 'reponse', i)).voix ?? null
    choix.value = i
  }
  catch { erreur.value = t('accueil.questions.erreur') }
  finally { envoi.value = false }
}

async function lancerRecherche() {
  const q = terme.value.trim()
  if (q.length < 2) return
  envoi.value = true
  erreur.value = ''
  resultat.value = null
  choix.value = null
  try {
    resultat.value = await chercher(props.q.cle, q)
    cherche.value = q
    noter('reponse')
  }
  catch (e) {
    const statut = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
    erreur.value = t(statut === 400 && cherchePays(props.q.recherche) ? 'accueil.questions.pays_inconnu' : 'accueil.questions.erreur')
  }
  finally { envoi.value = false }
}

function ecrire() {
  noter('reponse')
  emit('ecrire', `${props.q.question}\n${terme.value.trim()}`)
}

function moins() {
  ecartee.value = true
  geste(props.q.cle, 'moins').catch(() => {})
}

// Vue : la moitié de la carte à l'écran, une fois.
const racine = ref<HTMLElement | null>(null)
let vigie: IntersectionObserver | undefined
onMounted(() => {
  if (!racine.value || !userStore.isAuthenticated) return
  vigie = new IntersectionObserver((e) => {
    if (!e.some(x => x.isIntersecting)) return
    vigie?.disconnect()
    noter('vue')
  }, { threshold: 0.5 })
  vigie.observe(racine.value)
})
onBeforeUnmount(() => vigie?.disconnect())
</script>
