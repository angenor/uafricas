<script setup lang="ts">
/**
 * Un défi (feature 013) dans le gabarit de l'arène : l'en-tête avec le bouton
 * pour le relever, le podium, puis le reste du classement. Consultable sans
 * connexion, et une fois la période passée.
 */
import { useDureeRestante, messageErreurJeu, type ResultatsDefiAPI } from '~/composables/useJeu'
import type { PlacePodium } from '~/components/jeu/Podium.vue'

definePageMeta({ layout: false })

const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const dureeRestante = useDureeRestante()
const suffixeRang = useSuffixeRang()
const route = useRoute()
const id = computed(() => String(route.params.id))

const { resultatsDefi, jouerDefi } = useJeu()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()

const resultats = ref<ResultatsDefiAPI | null>(null)
const chargement = ref(true)
const erreur = ref('')
const lancement = ref(false)

const titre = computed(() => {
  const d = resultats.value?.defi
  if (!d) return t('jeu.resultats_defi.defi')
  const jour = formaterDate(`${d.periode_debut}T00:00:00Z`, {
    day: 'numeric', month: 'long', timeZone: 'UTC',
  })
  return d.periodicite === 'jour' ? t('jeu.resultats_defi.titre_jour', { jour }) : t('jeu.resultats_defi.titre_semaine', { jour })
})

useHead(() => ({ title: t('jeu.titre_page', { titre: titre.value }) }))

/** Le membre peut-il encore jouer ou reprendre ce défi ? */
const jouable = computed(() => {
  const r = resultats.value
  if (!r) return false
  const partie = r.defi.ma_partie
  return (r.en_cours && !partie) || partie?.etat === 'en_cours'
})

const duree = (ms: number) => {
  const s = Math.round(ms / 1000)
  return s >= 60
    ? t('jeu.resultats_defi.duree_min', { m: Math.floor(s / 60), s: String(s % 60).padStart(2, '0') })
    : t('jeu.minuteur.secondes', { n: s })
}

/** Titre d'en-tête : le sur-titre dit déjà « Défi du jour » ou « de la semaine ». */
const titreCourt = computed(() => titre.value.replace(/^Défi (du|de la semaine du) /, (_m, q: string) => (q === 'du' ? '' : 'Semaine du ')))
const estJour = computed(() => resultats.value?.defi.periodicite === 'jour')
const statsEnTete = computed(() => {
  const r = resultats.value
  if (!r) return []
  return [
    { valeur: r.participants, libelle: r.participants > 1 ? 'joueurs' : 'joueur' },
    { valeur: r.en_cours ? dureeRestante(r.defi.fin_at) : 'terminé', libelle: r.en_cours ? 'avant la fin' : 'défi' },
    ...(r.moi ? [{ valeur: `${r.moi.rang}${r.moi.rang === 1 ? t('jeu.bilan.suffixe_premier') : suffixeRang(r.moi.rang)}`, libelle: 'mon rang' }] : []),
  ]
})
const detailLigne = (l: { bonnes: number, temps_total_ms: number }) =>
  `${l.bonnes}/${resultats.value?.defi.nombre_epreuves ?? 0} · ${duree(l.temps_total_ms)}`
const podium = computed<PlacePodium[]>(() => (resultats.value?.podium ?? []).filter(l => l.rang <= 3).map(l => ({
  rang: l.rang,
  nom: `${l.prenom} ${l.nom}`,
  score: l.bonnes,
  detail: detailLigne(l),
  image: urlMedia(l.photo_url),
  moi: l.utilisateur_id === resultats.value?.moi?.utilisateur_id,
})))
const suite = computed(() => (resultats.value?.podium ?? []).filter(l => podium.value.length < 2 || l.rang > 3))
const MEDAILLES: Record<number, string> = { 1: 'bg-af-or text-[#3a2200]', 2: 'bg-[#c9ced6] text-af-encre', 3: 'bg-[#d08a54] text-white' }

const jouer = async () => {
  if (!userStore.isAuthenticated) {
    redirigerVersConnexion()
    return
  }
  lancement.value = true
  try {
    const res = await jouerDefi(id.value)
    if (res) await navigateTo(`/activites/partie/${res.partie_id}`)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, t('jeu.resultats_defi.echec_lancement'))
  }
  finally {
    lancement.value = false
  }
}

onMounted(async () => {
  try {
    resultats.value = await resultatsDefi(id.value)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, t('jeu.resultats_defi.introuvable'))
  }
  finally {
    chargement.value = false
  }
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: t('jeu.activites'), vers: '/activites' }, { libelle: titre }]" />
    </template>

    <template #rail>
      <JeuRailAffrontements
        actuel="/activites/defis"
        :astuces="[
          'Même série pour tout le monde : seul le plus rapide départage les ex aequo.',
          'Une seule partie par défi : prenez le temps de lire chaque question.',
          estJour ? 'Un nouveau défi chaque jour à minuit (temps universel).' : 'Un nouveau défi chaque lundi (temps universel).',
        ]"
      />
    </template>

    <div class="flex flex-col gap-8 pb-24">
      <div v-if="chargement" class="h-64 animate-pulse rounded-lg bg-af-bordure" />

      <JeuEtatVide v-else-if="!resultats" titre="Ce défi s'est évaporé." :texte="erreur || 'Il est introuvable.'">
        <JeuBoutonJeu variante="contour" icone="fa-solid fa-gamepad" vers="/activites">Autres jeux</JeuBoutonJeu>
      </JeuEtatVide>

      <template v-else>
        <JeuEnTeteJeu
          :sur-titre="estJour ? 'Défi du jour' : 'Défi de la semaine'"
          :titre="titreCourt"
          :accroche="resultats.defi.titre ?? undefined"
          :images="[estJour ? '/medias-jeu/culture/kente.jpg' : '/medias-jeu/culture/bogolan.jpg']"
          :regles="[`${resultats.defi.nombre_epreuves} questions`, 'Une seule partie', 'Le chrono départage']"
          :stats="statsEnTete"
        >
          <template v-if="jouable || erreur" #action>
            <JeuBoutonJeu v-if="jouable" icone="fa-solid fa-play" :desactive="lancement" @click="jouer">
              {{ resultats.defi.ma_partie ? t('jeu.carte_defi.reprendre') : t('jeu.carte_defi.relever') }}
            </JeuBoutonJeu>
            <p v-if="erreur" class="text-[14px]/[1.4] font-semibold text-af-or" role="alert">{{ erreur }}</p>
          </template>
          <template v-if="resultats.moi" #scene>
            <div class="mx-auto flex flex-col items-center gap-1 rounded-lg bg-black/50 px-8 py-6 text-center">
              <span class="text-[12px] font-bold tracking-[0.12em] text-af-orange uppercase">Votre résultat</span>
              <span class="text-[56px]/[1] font-bold tabular-nums">{{ resultats.moi.bonnes }}<span class="text-[24px] text-white/60">/{{ resultats.defi.nombre_epreuves }}</span></span>
              <span class="text-[14px] font-semibold text-white/80"><font-awesome-icon icon="fa-solid fa-stopwatch" class="me-1" />{{ duree(resultats.moi.temps_total_ms) }}</span>
            </div>
          </template>
        </JeuEnTeteJeu>

        <section class="flex flex-col gap-5" aria-labelledby="titre-classement">
          <h2 id="titre-classement" class="flex items-center gap-2 text-[20px]/[1.3] font-bold text-af-encre">
            <font-awesome-icon icon="fa-solid fa-trophy" class="text-af-or" /> {{ t('jeu.resultats_defi.classement') }}
          </h2>

          <JeuEtatVide
            v-if="resultats.podium.length === 0"
            :titre="t('jeu.resultats_defi.personne')"
            texte="La première place est libre : prenez-la !"
          >
            <JeuBoutonJeu v-if="jouable" icone="fa-solid fa-play" :desactive="lancement" @click="jouer">{{ t('jeu.carte_defi.relever') }}</JeuBoutonJeu>
          </JeuEtatVide>

          <JeuPodium v-if="podium.length >= 2" :places="podium" class="mx-auto w-full max-w-xl" />

          <ol v-if="suite.length" class="flex flex-col gap-2" role="list">
            <li
              v-for="ligne in suite"
              :key="ligne.utilisateur_id"
              class="flex items-center gap-3 rounded-lg border bg-af-surface px-3 py-2.5 sm:px-4"
              :class="ligne.utilisateur_id === resultats.moi?.utilisateur_id ? 'border-af-orange shadow-[inset_4px_0_0_var(--color-af-orange)]' : 'border-af-bordure'"
            >
              <span class="grid size-8 shrink-0 place-items-center rounded-full text-[13px] font-bold tabular-nums" :class="MEDAILLES[ligne.rang] ?? 'bg-af-bordure text-af-corps'">{{ ligne.rang }}</span>
              <AfricansAvatar :nom="`${ligne.prenom} ${ligne.nom}`" :src="urlMedia(ligne.photo_url) ?? undefined" :taille="36" />
              <NuxtLink :to="`/profil/${ligne.utilisateur_id}`" class="min-w-0 flex-1 truncate text-[15px]/[1.4] font-bold text-af-encre hover:text-af-chocolat">
                {{ ligne.prenom }} {{ ligne.nom }} <AfricansPointIdentification :membre="ligne.utilisateur_id" /><template v-if="ligne.utilisateur_id === resultats.moi?.utilisateur_id"> (vous)</template>
              </NuxtLink>
              <span class="shrink-0 text-[14px]/[1.4] tabular-nums text-af-corps">
                <strong class="text-af-encre">{{ ligne.bonnes }}</strong>/{{ resultats.defi.nombre_epreuves }}
                <span class="ms-2 text-af-atone">{{ duree(ligne.temps_total_ms) }}</span>
              </span>
            </li>
          </ol>
        </section>
      </template>
    </div>
  </NuxtLayout>
</template>
