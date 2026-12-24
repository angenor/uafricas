<script setup lang="ts">
/**
 * Mon espace Humantech : ce que la maquette de Humantech ne dessine pas.
 *
 * - Une bibliothèque vivante accepte ou décline les rencontres qu'on lui
 *   demande, avec un mot si elle veut ; le demandeur annule tant que la
 *   rencontre n'a pas commencé. La réponse part aussi dans la messagerie.
 * - L'auteur d'un récit l'écoute, suit sa relecture et peut le retirer à tout
 *   moment : il quitte Librafrica et son fichier est effacé.
 *
 * - Une rencontre en ligne acceptée (« En visio », « Veillée en direct ») a sa
 *   salle de visio à deux, ouverte 10 minutes avant le début et jusqu'à
 *   30 minutes après la fin prévue (même salle que les rendez-vous).
 *
 * Les notifications `humantech.rencontre*` (rappels compris) mènent ici.
 */
import {
  useEspaceHumantech,
  type DecisionRencontre,
  type MonRecitHumantech,
  type RencontreHumantech,
} from '~/composables/useEspaceHumantech'

definePageMeta({ middleware: 'auth', layout: false })

const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { listerRencontres, repondre, listerRecits, retirerRecit, obtenirSalle, messageErreur } = useEspaceHumantech()

useHead({ title: () => t('bibliotheque.espace_humantech.meta_titre') })

const rencontres = ref<RencontreHumantech[]>([])
const recits = ref<MonRecitHumantech[]>([])
const chargement = ref(true)
const erreur = ref<string | null>(null)
const avis = ref<string | null>(null)

/** Le mot facultatif tapé sous chaque rencontre reçue. */
const mots = reactive<Record<string, string>>({})
/** L'action en cours (id), contre le double clic. */
const enCours = ref<string | null>(null)
/** Annuler une rencontre ou retirer un récit se confirme d'un second clic. */
const aConfirmer = ref<string | null>(null)

const recues = computed(() => rencontres.value.filter(r => r.sens === 'recue'))
const envoyees = computed(() => rencontres.value.filter(r => r.sens === 'envoyee'))
const rienDuTout = computed(() => !rencontres.value.length && !recits.value.length)

async function charger() {
  chargement.value = true
  erreur.value = null
  try {
    const [r, s] = await Promise.all([listerRencontres(), listerRecits()])
    rencontres.value = r
    recits.value = s
  }
  catch {
    erreur.value = t('bibliotheque.espace_humantech.erreur')
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)

async function decider(r: RencontreHumantech, decision: DecisionRencontre) {
  if (decision === 'annuler' && aConfirmer.value !== r.id) {
    aConfirmer.value = r.id
    return
  }
  enCours.value = r.id
  erreur.value = null
  avis.value = null
  try {
    const { statut } = await repondre(r.id, decision, mots[r.id] || '')
    r.statut = statut
    r.reponse = mots[r.id]?.trim() || null
    avis.value = t('bibliotheque.espace_humantech.envoye')
  }
  catch (e) {
    erreur.value = messageErreur(e) || t('bibliotheque.espace_humantech.erreur')
  }
  finally {
    enCours.value = null
    aConfirmer.value = null
  }
}

async function retirer(recit: MonRecitHumantech) {
  if (aConfirmer.value !== recit.id) {
    aConfirmer.value = recit.id
    return
  }
  enCours.value = recit.id
  erreur.value = null
  avis.value = null
  try {
    await retirerRecit(recit.id)
    recits.value = recits.value.filter(x => x.id !== recit.id)
    avis.value = t('bibliotheque.espace_humantech.retire')
  }
  catch (e) {
    erreur.value = messageErreur(e) || t('bibliotheque.espace_humantech.erreur')
  }
  finally {
    enCours.value = null
    aConfirmer.value = null
  }
}

// La salle s'ouvre et se ferme à l'heure, sans recharger la page (le serveur
// refait le contrôle quand on y entre).
const SALLE_AVANT_MS = 10 * 60_000
const SALLE_APRES_MS = 30 * 60_000
const maintenant = ref(Date.now())
let horloge: ReturnType<typeof setInterval> | null = null
onMounted(() => { horloge = setInterval(() => { maintenant.value = Date.now() }, 30_000) })
onBeforeUnmount(() => { if (horloge) clearInterval(horloge) })

const aUneSalle = (r: RencontreHumantech) => r.enLigne && r.statut === 'acceptee'
const salleOuverte = (r: RencontreHumantech) => {
  if (!aUneSalle(r)) return false
  const debut = new Date(r.debut).getTime()
  return maintenant.value >= debut - SALLE_AVANT_MS && maintenant.value <= debut + r.dureeMin * 60_000 + SALLE_APRES_MS
}
const enSalle = ref<RencontreHumantech | null>(null)
/** Ce que la salle affiche : le sujet et la personne en face. */
const rdvSalle = computed(() => enSalle.value && {
  id: enSalle.value.id,
  sujet: enSalle.value.sujet,
  autre: {
    id: enSalle.value.personneId,
    prenom: enSalle.value.personne,
    nom: '',
    slug: null,
    photoUrl: enSalle.value.photo,
    fonction: null,
    pays: null,
  },
})

/** Une rencontre passée garde son statut, mais on la dit passée (sauf pendant
 *  qu'elle se tient dans sa salle). */
const cleStatut = (r: RencontreHumantech) =>
  r.passee && !salleOuverte(r) && (r.statut === 'demandee' || r.statut === 'acceptee') ? 'passee' : r.statut

const STYLES_STATUT: Record<string, string> = {
  demandee: 'bg-af-chocolat/10 text-af-chocolat',
  acceptee: 'bg-af-vert/10 text-af-vert',
  refusee: 'bg-af-fond text-af-corps',
  annulee: 'bg-af-fond text-af-corps',
  passee: 'bg-af-fond text-af-atone',
  en_attente: 'bg-af-chocolat/10 text-af-chocolat',
  valide: 'bg-af-vert/10 text-af-vert',
  refuse: 'bg-af-live/10 text-af-live',
}

const peutRepondre = (r: RencontreHumantech) => r.sens === 'recue' && r.statut === 'demandee' && !r.passee
const peutAnnuler = (r: RencontreHumantech) => r.sens === 'envoyee' && ['demandee', 'acceptee'].includes(r.statut) && !r.passee

/** Le jour et l'heure tels que le demandeur les a choisis, dans son fuseau. */
const quand = (r: RencontreHumantech) => t('bibliotheque.espace_humantech.quand', {
  jour: formaterDate(r.jour + 'T12:00:00'),
  heure: r.heure,
  fuseau: r.fuseau,
})

const minutes = (s: number) => Math.max(1, Math.round(s / 60))
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: t('media.nav.mon_compte'), vers: '/mon-compte/profil' }, { libelle: t('bibliotheque.espace_humantech.fil') }]"
      />
    </template>

    <div class="flex flex-col gap-8">
      <header>
        <h1 class="text-[24px]/[1.3] text-af-encre">{{ t('bibliotheque.espace_humantech.titre') }}</h1>
        <p class="mt-1 text-[14px]/[1.5] text-af-corps">{{ t('bibliotheque.espace_humantech.sous_titre') }}</p>
      </header>

      <p v-if="avis" role="status" class="rounded border border-af-vert/30 bg-af-vert/5 px-4 py-3 text-sm text-af-vert">{{ avis }}</p>
      <p v-if="erreur" role="alert" class="rounded border border-af-live/30 bg-af-live/5 px-4 py-3 text-sm text-af-live">{{ erreur }}</p>

      <div v-if="chargement" class="flex flex-col gap-3" aria-hidden="true">
        <div v-for="n in 3" :key="n" class="h-24 animate-pulse rounded-lg bg-af-surface" />
      </div>

      <div v-else-if="rienDuTout && !erreur" class="rounded-lg border border-af-bordure bg-af-surface px-6 py-10 text-center">
        <p class="text-af-encre">{{ t('bibliotheque.espace_humantech.vide') }}</p>
        <p class="mt-1 text-sm text-af-corps">{{ t('bibliotheque.espace_humantech.vide_aide') }}</p>
        <NuxtLink to="/bibliotheque/humaine/annuaire" class="mt-5 inline-block rounded bg-af-chocolat px-5 py-2 text-sm font-semibold text-af-surface">
          {{ t('bibliotheque.espace_humantech.trouver') }}
        </NuxtLink>
      </div>

      <template v-else>
        <!-- Les rencontres qu'on me demande : j'y réponds. -->
        <section v-if="recues.length" class="flex flex-col gap-3" aria-labelledby="titre-recues">
          <h2 id="titre-recues" class="text-[18px] text-af-encre">{{ t('bibliotheque.espace_humantech.recues') }}</h2>
          <article v-for="r in recues" :key="r.id" class="rounded-lg border border-af-bordure bg-af-surface p-5">
            <div class="flex flex-wrap items-start justify-between gap-3">
              <div class="min-w-0">
                <p class="font-semibold text-af-encre">{{ r.sujet }}</p>
                <p class="mt-0.5 text-sm text-af-corps">{{ r.personne }} · {{ r.format }} · {{ r.duree }}</p>
                <p class="text-sm text-af-atone tabular-nums">{{ quand(r) }}</p>
              </div>
              <span class="shrink-0 rounded-full px-3 py-1 text-xs font-semibold" :class="STYLES_STATUT[cleStatut(r)]">
                {{ t(`bibliotheque.espace_humantech.statut.${cleStatut(r)}`) }}
              </span>
            </div>
            <blockquote v-if="r.mot" class="mt-3 border-s-2 border-af-bordure ps-3 text-sm text-af-corps whitespace-pre-line">{{ r.mot }}</blockquote>
            <p v-if="r.reponse" class="mt-3 text-sm text-af-corps"><span class="font-semibold text-af-encre">{{ t('bibliotheque.espace_humantech.votre_reponse') }} :</span> {{ r.reponse }}</p>
            <div v-if="aUneSalle(r) && (salleOuverte(r) || !r.passee)" class="mt-4 flex flex-wrap items-center gap-3 border-t border-af-bordure pt-4">
              <button v-if="salleOuverte(r)" type="button" class="cursor-pointer rounded bg-af-chocolat px-5 py-2 text-sm font-semibold text-af-surface" @click="enSalle = r">
                {{ t('bibliotheque.espace_humantech.salle.rejoindre') }}
              </button>
              <p class="text-sm text-af-corps">
                {{ salleOuverte(r) ? t('bibliotheque.espace_humantech.salle.ouverte') : t('bibliotheque.espace_humantech.salle.annonce') }}
              </p>
            </div>

            <div v-if="peutRepondre(r)" class="mt-4 flex flex-col gap-3">
              <label class="flex flex-col gap-1 text-sm text-af-corps">
                {{ t('bibliotheque.espace_humantech.mot_label', { nom: r.personne }) }}
                <textarea v-model="mots[r.id]" rows="2" maxlength="500" class="rounded border border-af-bordure bg-af-fond px-3 py-2 text-af-encre" />
              </label>
              <div class="flex flex-wrap gap-3">
                <button type="button" class="cursor-pointer rounded bg-af-chocolat px-5 py-2 text-sm font-semibold text-af-surface disabled:cursor-not-allowed disabled:opacity-50" :disabled="enCours === r.id" @click="decider(r, 'accepter')">
                  {{ t('bibliotheque.espace_humantech.accepter') }}
                </button>
                <button type="button" class="cursor-pointer rounded border border-af-encre px-5 py-2 text-sm font-semibold text-af-encre disabled:cursor-not-allowed disabled:opacity-50" :disabled="enCours === r.id" @click="decider(r, 'decliner')">
                  {{ t('bibliotheque.espace_humantech.decliner') }}
                </button>
                <NuxtLink to="/messagerie" class="self-center text-sm text-af-chocolat hover:underline">{{ t('bibliotheque.espace_humantech.ecrire') }}</NuxtLink>
              </div>
            </div>
          </article>
        </section>

        <!-- Celles que j'ai demandées : je peux les annuler avant l'heure. -->
        <section v-if="envoyees.length" class="flex flex-col gap-3" aria-labelledby="titre-envoyees">
          <h2 id="titre-envoyees" class="text-[18px] text-af-encre">{{ t('bibliotheque.espace_humantech.envoyees') }}</h2>
          <article v-for="r in envoyees" :key="r.id" class="rounded-lg border border-af-bordure bg-af-surface p-5">
            <div class="flex flex-wrap items-start justify-between gap-3">
              <div class="min-w-0">
                <p class="font-semibold text-af-encre">{{ r.sujet }}</p>
                <p class="mt-0.5 text-sm text-af-corps">{{ r.personne }} · {{ r.format }} · {{ r.duree }}</p>
                <p class="text-sm text-af-atone tabular-nums">{{ quand(r) }}</p>
              </div>
              <span class="shrink-0 rounded-full px-3 py-1 text-xs font-semibold" :class="STYLES_STATUT[cleStatut(r)]">
                {{ t(`bibliotheque.espace_humantech.statut.${cleStatut(r)}`) }}
              </span>
            </div>
            <p v-if="r.reponse" class="mt-3 text-sm text-af-corps"><span class="font-semibold text-af-encre">{{ t('bibliotheque.espace_humantech.son_mot') }} :</span> {{ r.reponse }}</p>
            <div v-if="aUneSalle(r) && (salleOuverte(r) || !r.passee)" class="mt-4 flex flex-wrap items-center gap-3 border-t border-af-bordure pt-4">
              <button v-if="salleOuverte(r)" type="button" class="cursor-pointer rounded bg-af-chocolat px-5 py-2 text-sm font-semibold text-af-surface" @click="enSalle = r">
                {{ t('bibliotheque.espace_humantech.salle.rejoindre') }}
              </button>
              <p class="text-sm text-af-corps">
                {{ salleOuverte(r) ? t('bibliotheque.espace_humantech.salle.ouverte') : t('bibliotheque.espace_humantech.salle.annonce') }}
              </p>
            </div>
            <div v-if="peutAnnuler(r)" class="mt-4 flex flex-wrap items-center gap-3">
              <button type="button" class="cursor-pointer text-sm font-semibold text-af-chocolat hover:underline disabled:cursor-not-allowed disabled:opacity-50" :disabled="enCours === r.id" @click="decider(r, 'annuler')">
                {{ aConfirmer === r.id ? t('bibliotheque.espace_humantech.confirmer_annuler') : t('bibliotheque.espace_humantech.annuler') }}
              </button>
              <NuxtLink to="/messagerie" class="text-sm text-af-chocolat hover:underline">{{ t('bibliotheque.espace_humantech.ecrire') }}</NuxtLink>
            </div>
          </article>
        </section>

        <!-- Mes récits : les écouter, suivre leur relecture, les retirer. -->
        <section class="flex flex-col gap-3" aria-labelledby="titre-recits">
          <div class="flex flex-wrap items-baseline justify-between gap-3">
            <h2 id="titre-recits" class="text-[18px] text-af-encre">{{ t('bibliotheque.espace_humantech.recits') }}</h2>
            <NuxtLink to="/bibliotheque/humaine/enregistrer" class="text-sm text-af-chocolat hover:underline">{{ t('bibliotheque.espace_humantech.enregistrer') }}</NuxtLink>
          </div>
          <p v-if="!recits.length" class="text-sm text-af-atone">{{ t('bibliotheque.espace_humantech.aucun_recit') }}</p>
          <article v-for="recit in recits" :key="recit.id" class="rounded-lg border border-af-bordure bg-af-surface p-5">
            <div class="flex flex-wrap items-start justify-between gap-3">
              <div class="min-w-0">
                <p class="font-semibold text-af-encre">{{ recit.titre }}</p>
                <p class="mt-0.5 text-sm text-af-atone tabular-nums">
                  {{ [recit.sujet, recit.langue, t('bibliotheque.espace_humantech.minutes', { n: minutes(recit.duree) }), formaterDate(recit.date)].filter(Boolean).join(' · ') }}
                </p>
              </div>
              <span class="shrink-0 rounded-full px-3 py-1 text-xs font-semibold" :class="STYLES_STATUT[recit.statut]">
                {{ t(`bibliotheque.espace_humantech.recit_statut.${recit.statut}`) }}
              </span>
            </div>
            <p v-if="recit.motif" class="mt-2 text-sm text-af-corps">{{ t('bibliotheque.espace_humantech.motif', { motif: recit.motif }) }}</p>
            <template v-if="recit.adresse">
              <video v-if="recit.type === 'video'" :src="recit.adresse" controls preload="metadata" playsinline class="mt-3 w-full max-w-xl rounded" />
              <audio v-else :src="recit.adresse" controls preload="metadata" class="mt-3 w-full max-w-xl" />
            </template>
            <button type="button" class="mt-3 cursor-pointer text-sm font-semibold text-af-chocolat hover:underline disabled:cursor-not-allowed disabled:opacity-50" :disabled="enCours === recit.id" @click="retirer(recit)">
              {{ aConfirmer === recit.id ? t('bibliotheque.espace_humantech.confirmer_retirer') : t('bibliotheque.espace_humantech.retirer') }}
            </button>
          </article>
        </section>
      </template>
    </div>

    <!-- La salle, au-dessus de la barre du bas et de la messagerie. -->
    <Teleport to="body">
      <div v-if="rdvSalle" class="fixed inset-0 z-[990]">
        <SocialRendezVousSalle :rdv="rdvSalle" :charger="obtenirSalle" @fermer="enSalle = null" />
      </div>
    </Teleport>
  </NuxtLayout>
</template>
