<script setup lang="ts">
/**
 * Ma ligue de la semaine (feature 017, US1) : 30 joueurs de même division,
 * classés par le score de jeu gagné depuis lundi. Les 7 premiers montent, les
 * 5 derniers descendent (moins dans une petite ligue).
 */
import type { LigueDetailAPI, TableauJoueurAPI, ZoneLigue } from '~/composables/useLigue'
import { LIBELLES_ZONE } from '~/composables/useLigue'
import type { ClassementAmisAPI, LiguePriveeDetail, LiguePriveeResume } from '~/composables/useLiguesAmis'
import { NOM_LIGUE_MAX, NOM_LIGUE_MIN, lienInvitationLigue } from '~/composables/useLiguesAmis'
import { messageErreurJeu } from '~/composables/useJeu'

definePageMeta({ layout: false })
useHead({ title: 'Ma ligue | Activités | AfricanS' })

const userStore = useUserStore()
const { monTableau, obtenirLigue } = useLigue()

const tableau = ref<TableauJoueurAPI | null>(null)
const ligue = ref<LigueDetailAPI | null>(null)
const chargement = ref(true)
const erreur = ref('')

const CLASSES_LIGNE: Record<ZoneLigue, string> = {
  montee: 'bg-af-vert/[0.06]',
  maintien: '',
  descente: 'bg-af-live/[0.05]',
}

onMounted(async () => {
  try {
    tableau.value = await monTableau()
    if (tableau.value?.ligue) ligue.value = await obtenirLigue(tableau.value.ligue.id)
  }
  catch {
    erreur.value = 'Impossible de charger votre ligue pour le moment.'
  }
  finally {
    chargement.value = false
  }
})

const finSemaine = computed(() => ligue.value
  ? new Date(ligue.value.fin_semaine).toLocaleString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit', timeZone: 'Africa/Dakar' })
  : '')

/** Libellé d'une frontière de zone, posé au-dessus de la première ligne de la zone. */
const frontiere = (i: number): string | null => {
  const m = ligue.value?.membres
  if (!m) return null
  if (i === 0 && m[0]?.zone === 'montee') return LIBELLES_ZONE.montee
  if (i > 0 && m[i]?.zone !== m[i - 1]?.zone) return LIBELLES_ZONE[m[i]!.zone]
  return null
}

// ─── Feature 024 : entre amis, ligues privées, e-mails du jeu ────────────────

const route = useRoute()
const router = useRouter()
const { redirigerVersConnexion } = useAuth()
const {
  classementAmis, mesLiguesPrivees, creerLigue, rejoindreLigue, obtenirLigue: obtenirLiguePrivee,
  modifierLigue, supprimerLigue, quitterLigue, obtenirPreferences, enregistrerPreferences,
} = useLiguesAmis()

type Periode = 'en_cours' | 'precedente'
const ONGLETS_PERIODE = [
  { valeur: 'en_cours', libelle: 'Cette semaine' },
  { valeur: 'precedente', libelle: 'Semaine dernière' },
]

const amis = ref<ClassementAmisAPI | null>(null)
const periodeAmis = ref<Periode>('en_cours')
const erreurAmis = ref('')

const liguesPrivees = ref<LiguePriveeResume[]>([])
const erreurLigues = ref('')
const nomNouvelle = ref('')
const codeSaisi = ref('')
const enCours = ref(false)
const messageLigues = ref('')

const detail = ref<LiguePriveeDetail | null>(null)
const ouverteId = ref<string | null>(null)
const periodeDetail = ref<Periode>('en_cours')
const erreurDetail = ref('')
const nomEdition = ref('')
const copie = ref(false)
/** Lien affiché à recopier quand le navigateur refuse toute copie. */
const lienManuel = ref('')
const confirmation = ref<null | 'supprimer' | 'quitter'>(null)
const modaleCreation = ref(false)

const emailsJeu = ref<boolean | null>(null)
const erreurPrefs = ref('')

/** Code d'invitation reçu dans l'URL (`?code=ABC123`). */
const codeInvitation = computed(() => {
  const c = route.query.code
  return typeof c === 'string' && c.trim() ? c.trim().toUpperCase() : ''
})

const nomValide = (nom: string) => {
  const n = nom.trim().length
  return n >= NOM_LIGUE_MIN && n <= NOM_LIGUE_MAX
}

const formaterSemaine = (iso: string) =>
  new Date(`${iso}T12:00:00Z`).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long', year: 'numeric' })

const chargerSocial = async () => {
  if (!userStore.accessToken) return
  const [a, l, p] = await Promise.allSettled([classementAmis(), mesLiguesPrivees(), obtenirPreferences()])
  if (a.status === 'fulfilled') amis.value = a.value
  else erreurAmis.value = messageErreurJeu(a.reason, 'Impossible de charger le classement entre amis.')
  if (l.status === 'fulfilled') liguesPrivees.value = l.value
  else erreurLigues.value = messageErreurJeu(l.reason, 'Impossible de charger vos ligues privées.')
  if (p.status === 'fulfilled') emailsJeu.value = p.value?.emails_jeu ?? true
  else erreurPrefs.value = messageErreurJeu(p.reason, 'Impossible de charger vos préférences.')
}

onMounted(chargerSocial)
watch(() => userStore.accessToken, (jeton, avant) => {
  if (jeton && !avant) chargerSocial()
})

const ouvrir = async (id: string) => {
  if (ouverteId.value === id) {
    ouverteId.value = null
    detail.value = null
    return
  }
  ouverteId.value = id
  detail.value = null
  erreurDetail.value = ''
  periodeDetail.value = 'en_cours'
  copie.value = false
  lienManuel.value = ''
  try {
    detail.value = await obtenirLiguePrivee(id)
    nomEdition.value = detail.value?.nom ?? ''
  }
  catch (e) {
    erreurDetail.value = messageErreurJeu(e, 'Impossible d\'ouvrir cette ligue.')
  }
}

/** Remplace le détail ouvert et resynchronise la ligne correspondante de la liste. */
const appliquerDetail = (d: LiguePriveeDetail | null) => {
  if (!d) return
  detail.value = d
  ouverteId.value = d.id
  nomEdition.value = d.nom
  const ligne = liguesPrivees.value.find(l => l.id === d.id)
  if (ligne) {
    ligne.nom = d.nom
    ligne.code = d.code
  }
}

const creer = async () => {
  if (!nomValide(nomNouvelle.value) || enCours.value) return
  enCours.value = true
  messageLigues.value = ''
  try {
    const d = await creerLigue(nomNouvelle.value.trim())
    nomNouvelle.value = ''
    modaleCreation.value = false
    liguesPrivees.value = await mesLiguesPrivees()
    appliquerDetail(d)
  }
  catch (e) {
    messageLigues.value = messageErreurJeu(e, 'La ligue n\'a pas pu être créée.')
  }
  finally {
    enCours.value = false
  }
}

const rejoindre = async (code: string) => {
  if (!code.trim() || enCours.value) return
  enCours.value = true
  messageLigues.value = ''
  try {
    const d = await rejoindreLigue(code.trim())
    codeSaisi.value = ''
    liguesPrivees.value = await mesLiguesPrivees()
    appliquerDetail(d)
    if (codeInvitation.value) router.replace({ query: { ...route.query, code: undefined } })
  }
  catch (e) {
    const statut = (e as { status?: number, statusCode?: number })?.status ?? (e as { statusCode?: number })?.statusCode
    messageLigues.value = statut === 404
      ? 'Aucune ligue ne correspond à ce code.'
      : messageErreurJeu(e, 'Impossible de rejoindre cette ligue.')
  }
  finally {
    enCours.value = false
  }
}

const ignorerInvitation = () => router.replace({ query: { ...route.query, code: undefined } })

const copierLien = async () => {
  if (!detail.value) return
  const lien = lienInvitationLigue(detail.value.code)
  lienManuel.value = ''
  let reussi = false
  try {
    await navigator.clipboard.writeText(lien)
    reussi = true
  }
  catch {
    // Presse-papiers asynchrone refusé (contexte non sécurisé, permission) :
    // repli sur l'ancienne copie par sélection.
    const zone = document.createElement('textarea')
    zone.value = lien
    zone.setAttribute('readonly', '')
    zone.style.position = 'fixed'
    zone.style.opacity = '0'
    document.body.appendChild(zone)
    zone.select()
    try { reussi = document.execCommand('copy') }
    catch { reussi = false }
    zone.remove()
  }
  if (reussi) {
    copie.value = true
    setTimeout(() => { copie.value = false }, 2500)
  }
  else {
    lienManuel.value = lien
  }
}

const renommer = async () => {
  if (!detail.value || !nomValide(nomEdition.value) || nomEdition.value.trim() === detail.value.nom) return
  enCours.value = true
  erreurDetail.value = ''
  try {
    appliquerDetail(await modifierLigue(detail.value.id, { nom: nomEdition.value.trim() }))
  }
  catch (e) {
    erreurDetail.value = messageErreurJeu(e, 'Le nom n\'a pas pu être modifié.')
  }
  finally {
    enCours.value = false
  }
}

const regenererCode = async () => {
  if (!detail.value) return
  enCours.value = true
  erreurDetail.value = ''
  try {
    appliquerDetail(await modifierLigue(detail.value.id, { nouveau_code: true }))
  }
  catch (e) {
    erreurDetail.value = messageErreurJeu(e, 'Le code n\'a pas pu être renouvelé.')
  }
  finally {
    enCours.value = false
  }
}

const confirmer = async () => {
  if (!detail.value || !confirmation.value) return
  const id = detail.value.id
  enCours.value = true
  erreurDetail.value = ''
  try {
    if (confirmation.value === 'supprimer') await supprimerLigue(id)
    else await quitterLigue(id)
    confirmation.value = null
    ouverteId.value = null
    detail.value = null
    liguesPrivees.value = await mesLiguesPrivees()
  }
  catch (e) {
    confirmation.value = null
    erreurDetail.value = messageErreurJeu(e, 'L\'opération a échoué.')
  }
  finally {
    enCours.value = false
  }
}

const basculerEmails = async () => {
  if (emailsJeu.value === null) return
  const voulu = !emailsJeu.value
  emailsJeu.value = voulu
  erreurPrefs.value = ''
  try {
    const p = await enregistrerPreferences({ emails_jeu: voulu })
    emailsJeu.value = p?.emails_jeu ?? voulu
  }
  catch (e) {
    emailsJeu.value = !voulu
    erreurPrefs.value = messageErreurJeu(e, 'Votre préférence n\'a pas pu être enregistrée.')
  }
}

const lignesAmis = computed(() => amis.value?.[periodeAmis.value].lignes ?? [])
const lignesDetail = computed(() => detail.value?.[periodeDetail.value].lignes ?? [])
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Ma ligue' }]" />
    </template>

    <div class="flex flex-col gap-6 pb-24">
      <header>
        <h1 class="text-[24px]/[1.3] font-bold text-af-encre">
          {{ ligue ? `Ligue ${ligue.division.libelle}` : 'Ma ligue' }}
        </h1>
        <p class="mt-1 max-w-2xl text-[15px]/[1.6] text-af-corps">
          Chaque semaine, vous affrontez des joueurs de votre niveau. Les mieux classés montent d'une division
          dimanche soir, les derniers descendent.
          <template v-if="ligue">Fin de la semaine : {{ finSemaine }} (heure de Dakar).</template>
        </p>
      </header>

      <!-- Invitation reçue par lien : `?code=ABC123` -->
      <section
        v-if="codeInvitation"
        class="flex flex-col gap-3 rounded-[10px] border border-af-chocolat/40 bg-af-chocolat/[0.05] px-5 py-4 sm:flex-row sm:items-center"
        aria-labelledby="titre-invitation"
      >
        <font-awesome-icon icon="fa-solid fa-user-plus" class="hidden text-xl text-af-chocolat sm:block" />
        <div class="min-w-0 flex-1">
          <h2 id="titre-invitation" class="text-[16px]/[1.4] font-bold text-af-encre">Vous êtes invité dans une ligue privée</h2>
          <p class="text-[14px]/[1.5] text-af-corps">
            Code d'invitation : <span class="font-bold tracking-widest tabular-nums text-af-chocolat">{{ codeInvitation }}</span>
          </p>
        </div>
        <!-- Rendu côté client seulement : le jeton d'accès n'existe qu'après
             le rafraîchissement dans le navigateur, le serveur afficherait
             toujours la version visiteur (désaccord d'hydratation). -->
        <ClientOnly>
        <div class="flex flex-wrap gap-3">
          <AfricansBouton v-if="userStore.accessToken" :desactive="enCours" icone="fa-solid fa-check" @click="rejoindre(codeInvitation)">
            Rejoindre
          </AfricansBouton>
          <AfricansBouton v-else @click="redirigerVersConnexion()">Se connecter pour rejoindre</AfricansBouton>
          <AfricansBouton variante="secondaire" @click="ignorerInvitation">Ignorer</AfricansBouton>
        </div>
        </ClientOnly>
        <p v-if="messageLigues && userStore.accessToken" class="text-[13px]/[1.4] text-af-live sm:basis-full" role="alert">{{ messageLigues }}</p>
      </section>

      <div v-if="chargement" class="h-96 animate-pulse rounded-[10px] bg-af-bordure" />
      <p v-else-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>
      <p v-else-if="!userStore.accessToken" class="rounded-[10px] border border-af-bordure bg-af-surface px-5 py-8 text-center text-[15px]/[1.5] text-af-corps">
        <NuxtLink :to="{ path: '/login', query: { redirect: '/activites/ligue' } }" class="font-semibold text-af-chocolat hover:underline">Connectez-vous</NuxtLink>
        pour rejoindre une ligue.
      </p>
      <p v-else-if="!ligue" class="rounded-[10px] border border-af-bordure bg-af-surface px-5 py-8 text-center text-[15px]/[1.5] text-af-corps">
        Vous n'êtes pas encore dans une ligue cette semaine. Jouez une partie, relevez un défi ou répondez à un
        « Vrai ou fake ? » pour la rejoindre.
        <NuxtLink to="/activites" class="mt-2 block font-semibold text-af-chocolat hover:underline">Aller aux activités</NuxtLink>
      </p>

      <div v-else class="grid gap-6 lg:grid-cols-[minmax(0,1fr)_260px]">
        <ol class="overflow-hidden rounded-[10px] border border-af-bordure bg-af-surface">
          <template v-for="(m, i) in ligue.membres" :key="m.utilisateur_id">
            <li v-if="frontiere(i)" class="border-t border-af-bordure bg-af-fond px-4 py-1.5 text-[11px] font-semibold uppercase tracking-wide text-af-atone first:border-t-0">
              {{ frontiere(i) }}
            </li>
            <li class="flex items-center gap-3 border-t border-af-bordure px-4 py-2.5 first:border-t-0" :class="[CLASSES_LIGNE[m.zone], m.moi ? 'font-bold' : '']">
              <span class="w-6 text-right text-[14px] tabular-nums text-af-atone">{{ m.rang }}</span>
              <AfricansAvatar :nom="m.nom" :taille="32" />
              <span class="min-w-0 flex-1">
                <span class="block truncate text-[14px]/[1.4] text-af-encre">{{ m.moi ? 'Vous' : m.nom }}</span>
                <span v-if="m.pays" class="text-[12px]/[1.4] font-normal text-af-atone">{{ m.pays }}</span>
              </span>
              <span class="text-[15px] tabular-nums text-af-chocolat">{{ m.score }}</span>
            </li>
          </template>
        </ol>
        <div class="flex flex-col gap-4">
          <JeuLigueResume :tableau="tableau" />
          <JeuSerieResume v-if="tableau" :serie="tableau.serie" />
        </div>
      </div>

      <template v-if="userStore.accessToken && !chargement">
        <!-- ─── Entre amis ─────────────────────────────────────────────── -->
        <section class="flex flex-col gap-3" aria-labelledby="titre-amis">
          <div>
            <h2 id="titre-amis" class="text-[20px]/[1.3] font-bold text-af-encre">Entre amis</h2>
            <p class="text-[14px]/[1.5] text-af-corps">Votre score de la semaine face à celui de vos amis.</p>
          </div>
          <p v-if="erreurAmis" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreurAmis }}</p>
          <div v-else-if="!amis" class="h-40 animate-pulse rounded-[10px] bg-af-bordure" />
          <p v-else-if="amis.amis === 0" class="rounded-[10px] border border-af-bordure bg-af-surface px-5 py-6 text-center text-[15px]/[1.5] text-af-corps">
            Vous n'avez pas encore d'amis sur AfricanS : ajoutez-en pour vous mesurer à eux chaque semaine.
            <NuxtLink to="/profil" class="mt-2 block font-semibold text-af-chocolat hover:underline">Parcourir l'annuaire des membres</NuxtLink>
          </p>
          <div v-else class="overflow-hidden rounded-[10px] border border-af-bordure bg-af-surface">
            <AfricansOnglets v-model="periodeAmis" :onglets="ONGLETS_PERIODE" />
            <p class="px-4 pt-3 text-[12px]/[1.4] text-af-atone">
              Semaine du {{ formaterSemaine(amis[periodeAmis].semaine) }}
            </p>
            <ol v-if="lignesAmis.length" role="tabpanel">
              <li
                v-for="l in lignesAmis"
                :key="l.utilisateur_id"
                class="flex items-center gap-3 border-t border-af-bordure px-4 py-2.5 first:border-t-0"
                :class="l.moi ? 'bg-af-chocolat/[0.07] font-bold' : ''"
              >
                <span class="w-6 text-right text-[14px] tabular-nums text-af-atone">{{ l.rang }}</span>
                <AfricansAvatar :nom="l.nom" :taille="32" />
                <span class="min-w-0 flex-1">
                  <span class="block truncate text-[14px]/[1.4] text-af-encre">{{ l.moi ? 'Vous' : l.nom }}</span>
                  <span v-if="l.pays" class="text-[12px]/[1.4] font-normal text-af-atone">{{ l.pays }}</span>
                </span>
                <span class="text-[15px] tabular-nums text-af-chocolat">{{ l.score }}</span>
              </li>
            </ol>
            <p v-else class="px-4 py-6 text-center text-[14px]/[1.5] text-af-atone">Aucun score cette semaine.</p>
          </div>
        </section>

        <!-- ─── Mes ligues privées ─────────────────────────────────────── -->
        <section class="flex flex-col gap-3" aria-labelledby="titre-ligues-privees">
          <div class="flex flex-wrap items-end justify-between gap-3">
            <div>
              <h2 id="titre-ligues-privees" class="text-[20px]/[1.3] font-bold text-af-encre">Mes ligues privées</h2>
              <p class="text-[14px]/[1.5] text-af-corps">Créez une ligue entre proches, ou rejoignez-en une avec son code.</p>
            </div>
            <AfricansBouton icone="fa-solid fa-plus" @click="modaleCreation = true; messageLigues = ''">Créer une ligue</AfricansBouton>
          </div>

          <form class="flex flex-col gap-2 sm:flex-row sm:items-center" @submit.prevent="rejoindre(codeSaisi)">
            <label for="code-ligue" class="text-[14px] font-semibold text-af-encre">Rejoindre avec un code</label>
            <div class="flex gap-2">
              <input
                id="code-ligue"
                v-model="codeSaisi"
                type="text"
                autocomplete="off"
                maxlength="20"
                placeholder="ABC123"
                class="h-10 w-full min-w-0 rounded-lg border border-af-bordure bg-af-surface px-3 uppercase tracking-widest text-af-encre placeholder:text-af-atone-2 focus:border-af-chocolat focus:outline-none sm:w-40"
              >
              <AfricansBouton type="submit" variante="secondaire" :desactive="!codeSaisi.trim() || enCours">Rejoindre</AfricansBouton>
            </div>
          </form>
          <p v-if="messageLigues && !codeInvitation && !modaleCreation" class="text-[13px]/[1.4] text-af-live" role="alert">{{ messageLigues }}</p>

          <p v-if="erreurLigues" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreurLigues }}</p>
          <p v-else-if="!liguesPrivees.length" class="rounded-[10px] border border-dashed border-af-bordure px-5 py-6 text-center text-[14px]/[1.5] text-af-atone">
            Vous ne faites partie d'aucune ligue privée.
          </p>
          <ul v-else class="overflow-hidden rounded-[10px] border border-af-bordure bg-af-surface">
            <li v-for="l in liguesPrivees" :key="l.id" class="border-t border-af-bordure first:border-t-0">
              <button
                type="button"
                class="flex w-full items-center gap-3 px-4 py-3 text-left transition hover:bg-af-chocolat/[0.04] focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-af-chocolat"
                :aria-expanded="ouverteId === l.id"
                @click="ouvrir(l.id)"
              >
                <font-awesome-icon icon="fa-solid fa-ranking-star" class="text-af-chocolat" />
                <span class="min-w-0 flex-1">
                  <span class="block truncate text-[15px]/[1.4] font-semibold text-af-encre">{{ l.nom }}</span>
                  <span class="text-[12px]/[1.4] text-af-atone">{{ l.membres }} membre{{ l.membres > 1 ? 's' : '' }}</span>
                </span>
                <span v-if="l.createur" class="rounded-full bg-af-vert/10 px-2.5 py-0.5 text-[11px] font-semibold uppercase tracking-wide text-af-vert">Créateur</span>
                <font-awesome-icon icon="fa-solid fa-chevron-right" class="text-[12px] text-af-atone transition" :class="ouverteId === l.id ? 'rotate-90' : ''" />
              </button>

              <!-- Détail de la ligue ouverte -->
              <div v-if="ouverteId === l.id" class="border-t border-af-bordure bg-af-fond px-4 py-4">
                <p v-if="erreurDetail" class="mb-3 text-[13px]/[1.4] text-af-live" role="alert">{{ erreurDetail }}</p>
                <div v-if="!detail" class="h-32 animate-pulse rounded-[10px] bg-af-bordure" />
                <div v-else class="grid gap-4 lg:grid-cols-[minmax(0,1fr)_260px]">
                  <div class="overflow-hidden rounded-[10px] border border-af-bordure bg-af-surface">
                    <AfricansOnglets v-model="periodeDetail" :onglets="ONGLETS_PERIODE" />
                    <p class="px-4 pt-3 text-[12px]/[1.4] text-af-atone">
                      Semaine du {{ formaterSemaine(detail[periodeDetail].semaine) }}
                    </p>
                    <ol v-if="lignesDetail.length" role="tabpanel">
                      <li
                        v-for="m in lignesDetail"
                        :key="m.utilisateur_id"
                        class="flex items-center gap-3 border-t border-af-bordure px-4 py-2.5 first:border-t-0"
                        :class="m.moi ? 'bg-af-chocolat/[0.07] font-bold' : ''"
                      >
                        <span class="w-6 text-right text-[14px] tabular-nums text-af-atone">{{ m.rang }}</span>
                        <AfricansAvatar :nom="m.nom" :taille="32" />
                        <span class="min-w-0 flex-1">
                          <span class="block truncate text-[14px]/[1.4] text-af-encre">{{ m.moi ? 'Vous' : m.nom }}</span>
                          <span v-if="m.pays" class="text-[12px]/[1.4] font-normal text-af-atone">{{ m.pays }}</span>
                        </span>
                        <span class="text-[15px] tabular-nums text-af-chocolat">{{ m.score }}</span>
                      </li>
                    </ol>
                    <p v-else class="px-4 py-6 text-center text-[14px]/[1.5] text-af-atone">Aucun score sur cette semaine.</p>

                    <div v-if="detail.vainqueurs.length" class="border-t border-af-bordure px-4 py-3">
                      <h3 class="mb-2 text-[13px] font-semibold uppercase tracking-wide text-af-atone">Vainqueurs des semaines passées</h3>
                      <ul class="flex flex-col gap-1.5">
                        <li v-for="v in detail.vainqueurs" :key="v.semaine" class="flex items-center gap-2 text-[14px]/[1.4] text-af-corps">
                          <font-awesome-icon icon="fa-solid fa-trophy" class="text-amber-500" />
                          <span class="min-w-0 flex-1 truncate"><span class="font-semibold text-af-encre">{{ v.nom }}</span> · semaine du {{ formaterSemaine(v.semaine) }}</span>
                          <span class="tabular-nums text-af-chocolat">{{ v.score }}</span>
                        </li>
                      </ul>
                    </div>
                  </div>

                  <div class="flex flex-col gap-4">
                    <div class="rounded-[10px] border border-af-bordure bg-af-surface p-4 text-center">
                      <p class="text-[12px] font-semibold uppercase tracking-wide text-af-atone">Code d'invitation</p>
                      <p class="my-2 text-[32px]/[1.2] font-bold tracking-[0.2em] break-all text-af-chocolat">{{ detail.code }}</p>
                      <AfricansBouton variante="secondaire" :icone="copie ? 'fa-solid fa-check' : 'fa-solid fa-link'" pleine-largeur class="h-auto! min-h-10 py-2 leading-tight" @click="copierLien">
                        {{ copie ? 'Lien copié' : 'Copier le lien d\'invitation' }}
                      </AfricansBouton>
                      <div v-if="lienManuel" class="mt-3 text-left">
                        <label :for="`lien-${detail.id}`" class="text-[12px]/[1.4] text-af-atone">La copie automatique est bloquée : copiez ce lien.</label>
                        <input
                          :id="`lien-${detail.id}`"
                          :value="lienManuel"
                          readonly
                          class="mt-1 h-9 w-full rounded-lg border border-af-bordure bg-af-fond px-2 text-[12px] text-af-encre"
                          @focus="($event.target as HTMLInputElement).select()"
                        >
                      </div>
                    </div>

                    <form v-if="detail.createur" class="flex flex-col gap-2 rounded-[10px] border border-af-bordure bg-af-surface p-4" @submit.prevent="renommer">
                      <label :for="`nom-${detail.id}`" class="text-[14px] font-semibold text-af-encre">Nom de la ligue</label>
                      <input
                        :id="`nom-${detail.id}`"
                        v-model="nomEdition"
                        type="text"
                        :maxlength="NOM_LIGUE_MAX"
                        class="h-10 rounded-lg border border-af-bordure bg-af-surface px-3 text-af-encre focus:border-af-chocolat focus:outline-none"
                      >
                      <AfricansBouton type="submit" variante="secondaire" icone="fa-solid fa-pen" :desactive="enCours || !nomValide(nomEdition) || nomEdition.trim() === detail.nom">
                        Renommer
                      </AfricansBouton>
                      <AfricansBouton variante="secondaire" icone="fa-solid fa-arrows-rotate" :desactive="enCours" @click="regenererCode">
                        Nouveau code
                      </AfricansBouton>
                      <p class="text-[12px]/[1.4] text-af-atone">Un nouveau code rend l'ancien lien d'invitation inutilisable.</p>
                    </form>

                    <div class="flex flex-col gap-2">
                      <button
                        v-if="detail.createur"
                        type="button"
                        class="inline-flex h-10 items-center justify-center gap-2 rounded-lg border border-af-live/50 text-[15px] font-bold text-af-live transition hover:bg-af-live/[0.06]"
                        @click="confirmation = 'supprimer'"
                      >
                        <font-awesome-icon icon="fa-solid fa-trash" /> Supprimer la ligue
                      </button>
                      <button
                        type="button"
                        class="inline-flex h-10 items-center justify-center gap-2 rounded-lg text-[15px] font-semibold text-af-corps transition hover:bg-af-bordure/50"
                        @click="confirmation = 'quitter'"
                      >
                        <font-awesome-icon icon="fa-solid fa-right-from-bracket" /> Quitter la ligue
                      </button>
                    </div>
                  </div>
                </div>
              </div>
            </li>
          </ul>
        </section>

        <!-- ─── E-mails du jeu ─────────────────────────────────────────── -->
        <section class="flex items-start gap-4 rounded-[10px] border border-af-bordure bg-af-surface px-5 py-4" aria-labelledby="titre-emails-jeu">
          <div class="min-w-0 flex-1">
            <h2 id="titre-emails-jeu" class="text-[15px]/[1.4] font-semibold text-af-encre">Recevoir les e-mails du jeu</h2>
            <p class="text-[13px]/[1.5] text-af-atone">Résultat de ligue, série en danger, tournois. Les notifications restent visibles dans la cloche du site.</p>
            <p v-if="erreurPrefs" class="mt-1 text-[13px]/[1.4] text-af-live" role="alert">{{ erreurPrefs }}</p>
          </div>
          <button
            type="button"
            role="switch"
            :aria-checked="emailsJeu === true"
            aria-labelledby="titre-emails-jeu"
            :disabled="emailsJeu === null"
            class="relative mt-1 h-7 w-12 shrink-0 rounded-full transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat disabled:opacity-50"
            :class="emailsJeu ? 'bg-af-vert' : 'bg-af-bordure'"
            @click="basculerEmails"
          >
            <span class="absolute top-1 left-1 size-5 rounded-full bg-white shadow transition" :class="emailsJeu ? 'translate-x-5' : ''" />
          </button>
        </section>
      </template>
    </div>

    <AfricansModale v-model="modaleCreation" titre="Créer une ligue privée" icone="fa-solid fa-ranking-star">
      <form id="form-creer-ligue" class="flex flex-col gap-2" @submit.prevent="creer">
        <label for="nom-nouvelle-ligue" class="text-[14px] font-semibold text-af-encre">Nom de la ligue</label>
        <input
          id="nom-nouvelle-ligue"
          v-model="nomNouvelle"
          type="text"
          :maxlength="NOM_LIGUE_MAX"
          placeholder="Les cousins de Bamako"
          class="h-10 rounded-lg border border-af-bordure bg-af-surface px-3 text-af-encre placeholder:text-af-atone-2 focus:border-af-chocolat focus:outline-none"
        >
        <p class="text-[12px]/[1.4] text-af-atone">Entre {{ NOM_LIGUE_MIN }} et {{ NOM_LIGUE_MAX }} caractères. Vous recevrez un code à partager.</p>
        <p v-if="messageLigues" class="text-[13px]/[1.4] text-af-live" role="alert">{{ messageLigues }}</p>
      </form>
      <template #actions>
        <AfricansBouton variante="secondaire" @click="modaleCreation = false">Annuler</AfricansBouton>
        <AfricansBouton :desactive="enCours || !nomValide(nomNouvelle)" @click="creer">Créer</AfricansBouton>
      </template>
    </AfricansModale>

    <AfricansModale
      :model-value="confirmation !== null"
      :titre="confirmation === 'supprimer' ? 'Supprimer la ligue ?' : 'Quitter la ligue ?'"
      ton="chocolat"
      @update:model-value="v => { if (!v) confirmation = null }"
    >
      <p class="text-[15px]/[1.6] text-af-corps">
        <template v-if="confirmation === 'supprimer'">
          La ligue « {{ detail?.nom }} » et son classement disparaîtront pour tous ses membres. Cette action est définitive.
        </template>
        <template v-else-if="detail?.createur">
          Vous quitterez « {{ detail?.nom }} ». La ligue passera à son membre le plus ancien.
        </template>
        <template v-else>
          Vous quitterez « {{ detail?.nom }} ». Vous pourrez la rejoindre de nouveau avec son code.
        </template>
      </p>
      <template #actions>
        <AfricansBouton variante="secondaire" @click="confirmation = null">Annuler</AfricansBouton>
        <AfricansBouton :desactive="enCours" @click="confirmer">
          {{ confirmation === 'supprimer' ? 'Supprimer' : 'Quitter' }}
        </AfricansBouton>
      </template>
    </AfricansModale>
  </NuxtLayout>
</template>
