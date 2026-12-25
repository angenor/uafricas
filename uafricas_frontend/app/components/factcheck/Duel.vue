<script setup lang="ts">
/**
 * Duel entre amis. Le serveur tire les dix sujets, garde les réponses de
 * chacun et compte : ici on ne voit celles de l'autre qu'à la fin.
 */
import type { AmiFactcheck, Choix, ChoixDuel, DuelFactcheck, DuelOuvert, InvitationFactcheck, MonDuel, Sujet } from '~/composables/useAfrofactcheck'

const { t } = useI18n()
const api = useAfrofactcheck()
const userStore = useUserStore()
const { route, aller, image, credit } = useEcranFactcheck()
const { exigerCompte, ouvrirFiche } = useContexteFactcheck()
const site = (useRuntimeConfig().public.siteUrl as string) || 'https://www.africans-world.org'
const texte = (v: unknown) => (typeof v === 'string' && v ? v : null)
const idDuel = computed(() => texte(route.query.duel))
const jeton = computed(() => texte(route.query.invitation))

const duel = shallowRef<DuelFactcheck | null>(null)
const invitation = shallowRef<InvitationFactcheck | null>(null)
const erreur = ref('')
const envoi = ref(false)
const charge = ref(true)

// ── Préparer ──
const choix = ref<ChoixDuel>('deux')
const q = ref('')
const amis = ref<AmiFactcheck[]>([])
const cherche = ref(false)
const ouverts = ref<DuelOuvert[]>([])
const miens = ref<MonDuel[]>([])
const second = ref('')
const demandeSecond = ref(false)

async function chargerPreparation() {
  const connecte = userStore.isAuthenticated
  const [o, a, m] = await Promise.all([
    api.duelsOuverts().catch(() => []),
    connecte ? api.amis().catch(() => []) : [],
    connecte ? api.moi().then(x => x.duels).catch(() => []) : [],
  ])
  ouverts.value = o
  amis.value = a.slice(0, 4)
  miens.value = m
}
let attente: ReturnType<typeof setTimeout> | undefined
let tour = 0
watch(q, () => {
  clearTimeout(attente)
  const n = ++tour
  if (!userStore.isAuthenticated) return
  attente = setTimeout(async () => {
    try {
      const l = await api.amis(q.value.trim())
      if (n === tour) { amis.value = l.slice(0, 4); cherche.value = true }
    }
    catch { /* la liste précédente reste */ }
  }, 180)
})

async function charger(muet = false) {
  if (!muet) { charge.value = true; duel.value = null; invitation.value = null; lienInvite.value = '' }
  erreur.value = ''
  try {
    if (jeton.value) invitation.value = await api.invitation(jeton.value)
    else if (idDuel.value) {
      if (!exigerCompte()) return
      duel.value = await api.duel(idDuel.value)
      lienInvite.value = sessionStorage.getItem(`factcheck-lien-${idDuel.value}`) ?? ''
    }
    else await chargerPreparation()
  }
  catch (e) { if (!muet) { erreur.value = messageErreur(e, t('factcheck.commun.erreur')); await chargerPreparation() } }
  finally { charge.value = false }
}
onMounted(() => charger())
watch([idDuel, jeton], () => { if (route.query.vue === 'duel') { revele.value = null; charger() } })

// L'adversaire répond quand il veut : on relit tant que la page l'attend.
const enAttente = computed(() => !!duel.value && ['attente', 'en_cours'].includes(duel.value.etat) && duel.value.facon !== 'ici' && (duel.value.etat === 'attente' ? duel.value.a_moi : duel.value.j_ai_fini))
let minuterie: ReturnType<typeof setInterval> | undefined
watch(enAttente, (oui) => {
  clearInterval(minuterie)
  if (oui && import.meta.client) minuterie = setInterval(() => { if (!document.hidden) charger(true) }, 15_000)
})
onBeforeUnmount(() => { clearInterval(minuterie); clearTimeout(attente) })

async function agir(f: () => Promise<unknown>) {
  if (envoi.value || !exigerCompte()) return
  envoi.value = true
  erreur.value = ''
  try { await f() }
  catch (e) { erreur.value = messageErreur(e, t('factcheck.commun.erreur')) }
  finally { envoi.value = false }
}
const lienInvite = ref('')
type Nouveau = Parameters<typeof api.creerDuel>[0]
const creer = (d: Nouveau) => agir(async () => {
  const r = await api.creerDuel({ choix: choix.value, ...d })
  // Le jeton n'est donné qu'une fois : l'onglet le garde pour réafficher le lien.
  if (r.jeton) sessionStorage.setItem(`factcheck-lien-${r.id}`, `${site}${URL_FACTCHECK}?vue=duel&invitation=${r.jeton}`)
  await aller({ vue: 'duel', duel: r.id })
})
const accepter = (d: DuelOuvert) => d.a_moi
  ? aller({ vue: 'duel', duel: d.id })
  : agir(async () => {
      try { await aller({ vue: 'duel', duel: (await api.geste(d.id, 'accepter')).id }) }
      catch (e) { ouverts.value = await api.duelsOuverts().catch(() => ouverts.value); throw e }
    })
const accepterCelui = () => agir(async () => { duel.value = await api.geste(duel.value!.id, 'accepter') })
const quitter = (g: 'decliner' | 'annuler') => agir(async () => { await api.geste(duel.value!.id, g); await aller({ vue: 'duel', duel: null }) })
const accepterInvitation = () => agir(async () => { const d = await api.accepterInvitation(jeton.value!); await aller({ vue: 'duel', duel: d.id, invitation: null }, true) })

// ── Jouer ──
/** Question dont la réponse vient de tomber : elle reste jusqu'à « Question suivante ». */
const revele = ref<string | null>(null)
const choixUn = ref<Choix | null>(null)
const choixDeux = ref<Choix | null>(null)
const ici = computed(() => duel.value?.facon === 'ici')
const miennes = computed(() => new Map((duel.value?.reponses ?? []).filter(r => r.cote === duel.value!.mon_cote).map(r => [r.sujet, r])))
const siennes = computed(() => new Map((duel.value?.reponses ?? []).filter(r => r.cote !== duel.value!.mon_cote).map(r => [r.sujet, r])))
const question = computed<Sujet | null>(() => {
  const d = duel.value
  if (!d) return null
  return d.questions.find(x => x.id === revele.value) ?? d.questions.find(x => !miennes.value.has(x.id)) ?? null
})
const rang = computed(() => duel.value && question.value ? duel.value.questions.findIndex(x => x.id === question.value!.id) : 0)
const verite = computed(() => question.value ? duel.value!.verites[question.value.id] ?? null : null)
const img = computed(() => question.value ? image(question.value, verite.value) : null)
const moiNom = computed(() => userStore.user?.prenom || t('factcheck.duel.vous'))
const autreNom = computed(() => duel.value?.autre?.prenom || t('factcheck.duel.joueur_deux'))
const joueurs = computed(() => {
  const d = duel.value
  if (!d) return []
  return [
    { cle: 'moi', nom: moiNom.value, rep: miennes.value, choix: choixUn.value },
    { cle: 'autre', nom: autreNom.value, rep: siennes.value, choix: choixDeux.value },
  ].map(j => ({ ...j, score: [...j.rep.values()].filter(r => r.juste).length, notes: d.questions.map(x => j.rep.get(x.id)?.juste) }))
})

function choisir(cle: string, c: Choix) {
  if (envoi.value || verite.value) return
  if (cle === 'moi') choixUn.value = c
  else choixDeux.value = c
  if (ici.value && !(choixUn.value && choixDeux.value)) return
  const s = question.value!.id
  agir(async () => {
    const d = await api.repondreDuel(duel.value!.id, s, choixUn.value!, ici.value ? choixDeux.value! : undefined)
    revele.value = s
    duel.value = d
  }).finally(() => { choixUn.value = null; choixDeux.value = null })
}
const suivante = () => { revele.value = null }

// ── Écran ──
const ecran = computed(() => {
  const d = duel.value
  if (charge.value) return 'charge'
  if (invitation.value) return 'invitation'
  if (!d) return 'preparer'
  if (d.etat === 'attente') return d.a_moi ? 'envoye' : 'recu'
  if (['expire', 'annule', 'decline'].includes(d.etat)) return 'clos'
  if (revele.value || (d.etat === 'en_cours' && !d.j_ai_fini)) return 'jeu'
  return d.etat === 'termine' ? 'resultat' : 'patience'
})
const resultat = computed(() => {
  const r = duel.value?.resultat
  if (!r) return null
  const ecart = r.moi.total - r.autre.total
  const titre = !ecart ? t('factcheck.duel.egalite') : ecart > 0 && !ici.value ? t('factcheck.duel.vous_gagnez') : t('factcheck.duel.gagne', { nom: ecart > 0 ? moiNom.value : autreNom.value })
  const sous = !ecart ? t('factcheck.duel.departager') : Math.abs(ecart) === 1 ? t('factcheck.duel.une_pres') : t('factcheck.duel.avance', { n: Math.abs(ecart) })
  return { ecart, titre, sous, cotes: [{ nom: moiNom.value, s: r.moi, chef: ecart > 0 }, { nom: autreNom.value, s: r.autre, chef: ecart < 0 }], r }
})
const reste = (iso: string) => { const n = Math.max(1, Math.ceil((new Date(iso).getTime() - Date.now()) / 3_600_000)); return t('factcheck.vote.reste', { n }, n) }
const enCours = computed(() => miens.value.filter(d => d.etat !== 'termine' || d.repondu > 0).slice(0, 4))
const tissu = { background: `url(${dessin('pagne-kita-2')}) 0 0/360px` }
</script>

<template>
  <div>
    <div class="mx-auto w-full max-w-[1240px] px-4 py-3"><FactcheckRetour /></div>
    <p v-if="erreur && ecran !== 'preparer'" class="mx-auto max-w-[1240px] px-4 pb-3 font-semibold text-af-faux" role="alert">{{ erreur }}</p>
    <div v-if="ecran === 'charge'" class="h-[560px] animate-pulse bg-af-bordure" role="status"><span class="sr-only">{{ $t('commun.etats.chargement') }}</span></div>

    <!-- Qui défiez-vous ? -->
    <section v-else-if="ecran === 'preparer'" class="px-3 py-8" :style="tissu">
      <div class="mx-auto w-full max-w-[860px] rounded-lg bg-af-surface p-4 md:p-8">
        <div class="flex flex-wrap items-center justify-between gap-3">
          <h1 class="text-[34px]/[1.1] text-af-chocolat md:text-[50px]/[1.1]">{{ $t('factcheck.duel.titre') }}</h1>
          <div class="flex flex-wrap gap-1.5" role="group" :aria-label="$t('factcheck.duel.sujets')">
            <button v-for="c in (['deux', 'afrique', 'afro'] as const)" :key="c" type="button" :aria-pressed="choix === c" class="min-h-11 rounded-lg border px-3.5 text-[15px] font-bold transition-colors duration-150" :class="choix === c ? 'border-af-chocolat bg-af-chocolat text-af-surface' : 'border-af-bordure hover:border-af-chocolat'" @click="choix = c">{{ $t(`factcheck.duel.choix.${c}`) }}</button>
          </div>
        </div>
        <p v-if="erreur" class="mt-3 font-semibold text-af-faux" role="alert">{{ erreur }}</p>
        <label class="mt-4 flex items-center rounded-lg border-2 border-af-chocolat ps-4 focus-within:outline-3 focus-within:outline-offset-2 focus-within:outline-af-encre">
          <font-awesome-icon icon="fa-solid fa-magnifying-glass" class="text-[20px] text-af-chocolat" />
          <input v-model="q" type="text" maxlength="24" autocomplete="off" :aria-label="$t('factcheck.duel.nom_ami')" :placeholder="$t('factcheck.duel.tapez')" class="min-h-15 min-w-0 flex-1 bg-transparent px-3.5 text-[19px] outline-none placeholder:text-af-atone" :disabled="!userStore.isAuthenticated">
        </label>
        <div class="mt-3.5 grid grid-cols-2 gap-2.5 md:grid-cols-4" aria-live="polite">
          <button v-for="a in amis" :key="a.id" type="button" :disabled="envoi" class="flex min-h-16 items-center gap-3.5 rounded-lg border border-af-bordure px-3 py-2 text-start transition-colors duration-150 hover:border-af-chocolat" :aria-label="$t('factcheck.duel.defier_nom', { nom: `${a.prenom} ${a.nom}` })" @click="creer({ facon: 'ami', ami: a.id })">
            <FactcheckPortrait :nom="a.prenom" :photo="api.resoudreMedia(a.photo)" :pays="a.pays" />
            <span class="min-w-0"><span class="block truncate font-(family-name:--font-af-titre) text-[19px]/[1.2]">{{ a.prenom }}</span><span class="block truncate text-[13px] text-af-atone">{{ a.nom }}</span><span class="font-bold text-af-chocolat">{{ $t('factcheck.duel.defier') }}</span></span>
          </button>
          <div v-if="q.trim() && cherche && !amis.length" class="col-span-full flex flex-wrap items-center gap-3">
            <p class="text-[17px]">{{ $t('factcheck.duel.pas_ami', { nom: q.trim() }) }}</p>
            <FactcheckBouton ton="plein" :disabled="envoi" @click="creer({ facon: 'lien', nom: q.trim() })">{{ $t('factcheck.duel.inviter') }}</FactcheckBouton>
          </div>
          <p v-else-if="userStore.isAuthenticated && !q && !amis.length" class="col-span-full text-[16px] text-af-atone">{{ $t('factcheck.duel.sans_ami') }}</p>
          <div v-else-if="!userStore.isAuthenticated" class="col-span-full flex flex-wrap items-center gap-3">
            <p class="text-[17px]">{{ $t('factcheck.duel.sans_compte') }}</p>
            <FactcheckBouton ton="plein" @click="exigerCompte()">{{ $t('factcheck.duel.se_connecter') }}</FactcheckBouton>
          </div>
        </div>
        <div class="my-4 flex items-center gap-3 text-af-atone before:h-px before:flex-1 before:bg-af-bordure after:h-px after:flex-1 after:bg-af-bordure"><span class="font-(family-name:--font-af-titre) text-[19px]">{{ $t('factcheck.commun.ou') }}</span></div>
        <div class="grid gap-3 md:grid-cols-2">
          <button type="button" :disabled="envoi" class="flex min-h-19 items-center gap-4 rounded-lg border-2 border-af-or bg-af-or px-5 text-start transition-colors duration-150 hover:border-af-orange hover:bg-af-orange" @click="creer({ facon: 'ouvert' })">
            <font-awesome-icon icon="fa-solid fa-bullhorn" class="text-[25px] text-af-chocolat" />
            <span><span class="block font-(family-name:--font-af-titre) text-[24px]/[1.2]">{{ $t('factcheck.duel.ouvert') }}</span><span class="text-[16px]">{{ $t('factcheck.duel.ouvert_aide') }}</span></span>
          </button>
          <button type="button" :aria-expanded="demandeSecond" class="flex min-h-19 items-center gap-4 rounded-lg border-2 border-af-chocolat px-5 text-start transition-colors duration-150 hover:bg-af-fond" @click="exigerCompte() && (demandeSecond = !demandeSecond)">
            <font-awesome-icon icon="fa-solid fa-user-group" class="text-[25px] text-af-chocolat" />
            <span><span class="block font-(family-name:--font-af-titre) text-[24px]/[1.2]">{{ $t('factcheck.duel.ici') }}</span><span class="text-[16px]">{{ $t('factcheck.duel.ici_aide') }}</span></span>
          </button>
        </div>
        <form v-if="demandeSecond" class="mt-3 flex flex-wrap items-end gap-2.5 rounded-lg bg-af-fond p-3.5" @submit.prevent="creer({ facon: 'ici', nom: second.trim() })">
          <label class="min-w-[220px] flex-1 text-[16px] font-bold">{{ $t('factcheck.duel.second') }}
            <input v-model="second" required maxlength="24" autocomplete="off" class="mt-1 block min-h-12 w-full rounded-lg border-2 border-af-chocolat/40 bg-af-surface px-3.5 text-[17px] font-normal focus-visible:border-af-chocolat">
          </label>
          <FactcheckBouton ton="plein" submit :disabled="envoi || !second.trim()">{{ $t('factcheck.duel.commencer') }}</FactcheckBouton>
        </form>

        <template v-if="enCours.length">
          <h2 class="mt-6 text-[23px]/[1.2]">{{ $t('factcheck.duel.mes_duels') }}</h2>
          <div class="mt-2 grid gap-2.5 md:grid-cols-2">
            <button v-for="d in enCours" :key="d.id" type="button" class="flex min-h-16 items-center gap-3.5 rounded-lg border border-af-bordure px-3 py-2 text-start transition-colors duration-150 hover:border-af-chocolat" @click="aller({ vue: 'duel', duel: d.id })">
              <FactcheckPortrait :nom="d.autre || '?'" :pays="d.pays" />
              <span class="min-w-0"><span class="block truncate font-(family-name:--font-af-titre) text-[19px]/[1.2]">{{ d.autre || $t('factcheck.duel.ouvert') }}</span>
                <span class="text-[15px] text-af-atone">{{ $t(d.etat === 'termine' ? 'factcheck.duel.etat.termine' : d.etat === 'attente' ? (d.a_moi ? 'factcheck.duel.etat.attend' : 'factcheck.duel.etat.vous_defie') : d.repondu < d.total ? 'factcheck.duel.etat.a_vous' : 'factcheck.duel.etat.a_lui') }}</span></span>
            </button>
          </div>
        </template>

        <h2 class="mt-6 text-[23px]/[1.2]">{{ $t('factcheck.duel.attendent') }}</h2>
        <div v-if="ouverts.length" class="mt-2 grid gap-2.5 md:grid-cols-3"><FactcheckDuelOuvert v-for="d in ouverts" :key="d.id" :duel="d" @accepter="accepter(d)" /></div>
        <p v-else class="mt-1.5 text-[16px] text-af-atone">{{ $t('factcheck.duel.aucun_ouvert') }}</p>
        <p class="mt-4 text-[15px] text-af-atone">{{ $t('factcheck.duel.tires') }}</p>
      </div>
    </section>

    <!-- Envoyé, ouvert, lien, reçu, invitation, clos, patience : une fiche sur pagne -->
    <section v-else-if="ecran !== 'jeu' && ecran !== 'resultat'" class="grid min-h-[560px] place-items-center px-3 py-10" :style="tissu">
      <div class="w-full max-w-[620px] rounded-lg bg-af-surface p-6 text-center md:p-9">
        <FilAnimal :nom="ecran === 'clos' ? 'bizarre' : 'bravo'" :taille="104" class="mx-auto" />
        <template v-if="ecran === 'invitation' && invitation">
          <h1 class="mt-3 text-[30px]/[1.15] text-af-chocolat md:text-[38px]/[1.15]">{{ $t('factcheck.duel.vous_defie', { nom: invitation.prenom }) }}</h1>
          <p class="mt-3 text-[18px]/[1.45]">{{ $t(invitation.ouverte ? 'factcheck.duel.invitation_aide' : 'factcheck.duel.invitation_close') }}</p>
          <div class="mt-5 flex flex-wrap justify-center gap-2.5">
            <FactcheckBouton v-if="invitation.ouverte" ton="plein" :disabled="envoi" @click="accepterInvitation">{{ $t(userStore.isAuthenticated ? 'factcheck.duel.accepter' : 'factcheck.duel.se_connecter') }}</FactcheckBouton>
            <FactcheckBouton @click="aller({ vue: 'jeu', jeu: 'pagne' })">{{ $t('factcheck.duel.jouer_seul') }}</FactcheckBouton>
          </div>
        </template>
        <template v-else-if="duel && ecran === 'envoye'">
          <h1 class="mt-3 text-[32px]/[1.15] text-af-chocolat md:text-[40px]/[1.15]">{{ duel.facon === 'ouvert' ? $t('factcheck.duel.est_ouvert') : duel.facon === 'lien' ? $t('factcheck.duel.invitez', { nom: autreNom }) : $t('factcheck.duel.envoye') }}</h1>
          <p class="mt-3 text-[18px]/[1.45]">{{ duel.facon === 'ouvert' ? $t('factcheck.duel.est_ouvert_aide') : duel.facon === 'lien' ? $t('factcheck.duel.invitez_aide') : $t('factcheck.duel.envoye_aide', { nom: autreNom }) }}</p>
          <p class="mt-2 text-[15px] text-af-atone">{{ reste(duel.expire_le) }}</p>
          <p v-if="duel.facon === 'lien' && !lienInvite" class="mt-2 text-[16px]">{{ $t('factcheck.duel.lien_perdu') }}</p>
          <div class="mt-5 flex flex-wrap justify-center gap-2.5">
            <FactcheckPartager v-if="lienInvite" :libelle="$t('factcheck.duel.partager_invitation')" :texte="$t('factcheck.duel.message_invitation', { nom: moiNom })" :url="lienInvite" />
            <FactcheckBouton v-if="duel.facon !== 'ouvert'" ton="plein" @click="aller({ vue: 'duel', duel: null })">{{ $t('factcheck.duel.autre_defi') }}</FactcheckBouton>
            <FactcheckBouton :disabled="envoi" @click="quitter('annuler')">{{ $t('factcheck.duel.annuler') }}</FactcheckBouton>
          </div>
        </template>
        <template v-else-if="duel && ecran === 'recu'">
          <h1 class="mt-3 text-[32px]/[1.15] text-af-chocolat md:text-[40px]/[1.15]">{{ $t('factcheck.duel.vous_defie', { nom: autreNom }) }}</h1>
          <p class="mt-3 text-[18px]/[1.45]">{{ $t('factcheck.duel.n_questions', { n: duel.total }, duel.total) }} {{ $t(`factcheck.duel.choix_long.${duel.choix}`) }}</p>
          <div class="mt-5 flex flex-wrap justify-center gap-2.5">
            <FactcheckBouton ton="plein" :disabled="envoi" @click="accepterCelui">{{ $t('factcheck.duel.accepter') }}</FactcheckBouton>
            <FactcheckBouton :disabled="envoi" @click="quitter('decliner')">{{ $t('factcheck.duel.decliner') }}</FactcheckBouton>
          </div>
        </template>
        <template v-else-if="duel">
          <h1 class="mt-3 text-[32px]/[1.15] text-af-chocolat md:text-[40px]/[1.15]">{{ ecran === 'patience' ? $t('factcheck.duel.patience', { nom: autreNom }) : $t(`factcheck.duel.clos.${duel.etat}`) }}</h1>
          <p class="mt-3 text-[18px]/[1.45]">{{ $t(ecran === 'patience' ? 'factcheck.duel.patience_aide' : 'factcheck.duel.clos.aide') }}</p>
          <p v-if="ecran === 'patience'" class="mt-2 text-[15px] text-af-atone">{{ reste(duel.expire_le) }}</p>
          <FactcheckBouton ton="plein" class="mt-5" @click="aller({ vue: 'duel', duel: null })">{{ $t('factcheck.duel.autre_defi') }}</FactcheckBouton>
        </template>
      </div>
    </section>

    <!-- Le match -->
    <section v-else-if="ecran === 'jeu' && duel && question && img" class="mx-auto grid w-full max-w-[1240px] grid-cols-2 gap-3 px-4 pt-2 pb-11 lg:grid-cols-[minmax(0,1fr)_minmax(0,2.1fr)_minmax(0,1fr)] lg:gap-[18px]">
      <article class="col-span-2 overflow-hidden rounded-lg border border-af-bordure bg-af-surface lg:col-span-1 lg:col-start-2 lg:row-start-1">
        <div class="relative h-[150px] md:h-[300px]">
          <img :src="img.src" :alt="img.alt" class="size-full object-cover">
          <span class="absolute start-3 top-3 rounded-lg bg-af-surface px-3 py-0.5 text-[15px] font-bold">{{ $t('factcheck.jeu.question', { n: rang + 1, total: duel.total }) }}, {{ $t(question.portee === 'afrodescendants' ? 'factcheck.lieu.afro' : 'factcheck.duel.choix.afrique') }}</span>
          <FactcheckTampon v-if="verite" :verdict="verite.verdict" class="absolute end-4 bottom-4" />
        </div>
        <div class="flex flex-col gap-3 p-4 md:p-7">
          <h2 class="text-[23px]/[1.2] md:text-[36px]/[1.15]"><bdi>{{ question.phrase }}</bdi></h2>
          <p v-if="!verite" class="text-[17px] text-af-atone">{{ $t(ici ? 'factcheck.duel.sans_copier' : 'factcheck.jeu.touchez') }}</p>
          <template v-else>
            <p class="text-[18px]/[1.45]" aria-live="polite"><bdi>{{ verite.reponse }}</bdi></p>
            <div class="flex flex-wrap gap-2.5">
              <FactcheckBouton ton="plein" @click="suivante">{{ $t(duel.etat === 'termine' ? 'factcheck.duel.voir_gagnant' : duel.j_ai_fini ? 'factcheck.duel.finir' : 'factcheck.duel.suivante') }}</FactcheckBouton>
              <FactcheckBouton @click="ouvrirFiche(question, verite)">{{ $t('factcheck.commun.preuve') }}</FactcheckBouton>
            </div>
          </template>
          <p class="text-[13px]/[1.35] text-af-atone">{{ credit(img) }}</p>
        </div>
      </article>
      <div v-for="(j, i) in joueurs" :key="j.cle" class="flex flex-col gap-3 overflow-hidden rounded-lg border border-af-bordure bg-af-surface pb-4 lg:row-start-1" :class="i ? 'lg:col-start-3' : 'lg:col-start-1'">
        <div class="flex items-center justify-between gap-2 px-3 py-2 font-(family-name:--font-af-titre) md:px-4.5" :class="i ? 'bg-af-chocolat text-af-surface' : 'bg-af-or'">
          <span class="min-w-0 truncate text-[20px] md:text-[25px]">{{ j.nom }}</span><b v-if="ici || !i" class="text-[30px]/none font-normal md:text-[40px]/none">{{ j.score }}</b>
        </div>
        <FactcheckGrains v-if="ici || !i" :notes="j.notes" petits class="px-1.5" />
        <div v-if="!verite && (ici || !i)" class="my-auto px-2.5 md:px-4.5">
          <FactcheckVraiFaux colonne :bloque="envoi || (ici && !!j.choix)" @choisir="c => choisir(j.cle, c)" />
          <p v-if="ici && j.choix" class="mt-2 text-center text-[15px] font-bold text-af-atone" aria-live="polite">{{ $t('factcheck.duel.repondu') }}</p>
        </div>
        <p v-else-if="!ici && i" class="my-auto px-4 text-center text-[16px]/[1.4] font-bold text-af-atone">{{ $t(duel.autre_a_fini ? 'factcheck.duel.autre_fini' : 'factcheck.duel.autre_joue', { nom: j.nom }) }}</p>
        <div v-else class="my-auto flex flex-col items-center gap-1.5 px-3 text-center" aria-live="polite">
          <span class="grid size-14 place-items-center rounded-full text-[24px]" :class="j.rep.get(question.id)?.juste ? 'bg-af-vert text-af-surface' : 'bg-af-bordure'"><font-awesome-icon :icon="`fa-solid ${j.rep.get(question.id)?.juste ? 'fa-check' : 'fa-xmark'}`" /></span>
          <strong class="text-[18px]">{{ $t(j.rep.get(question.id)?.juste ? 'factcheck.duel.un_point' : 'factcheck.duel.rate') }}</strong>
        </div>
      </div>
    </section>

    <!-- Le gagnant -->
    <FactcheckFete v-else-if="ecran === 'resultat' && resultat" :gagne="ici || resultat.ecart >= 0">
      <div class="mx-auto flex w-full max-w-[900px] flex-col items-center gap-3 text-center" aria-live="polite">
        <h1 class="text-[40px]/[1.05] text-balance md:text-[74px]/[1.02]">{{ resultat.titre }}</h1>
        <p class="text-[19px]">{{ resultat.sous }}</p>
        <div class="mt-14 grid w-full grid-cols-2 items-end gap-2.5 md:gap-[22px]">
          <div v-for="(c, i) in resultat.cotes" :key="i" class="relative flex flex-col items-center gap-2 rounded-lg border-t-[10px] bg-af-surface px-3 pt-5 pb-5 md:px-6" :class="[c.chef ? 'border-af-orange pt-18' : 'border-af-chocolat']">
            <FilAnimal v-if="c.chef" nom="fierte" :taille="120" class="absolute -top-[66px]" />
            <span class="max-w-full truncate font-(family-name:--font-af-titre) text-[23px]/[1.1] md:text-[30px]/[1.1]">{{ c.nom }}</span>
            <span class="font-(family-name:--font-af-titre) text-[29px]/none text-af-chocolat md:text-[44px]/none">{{ $t('factcheck.bilan.score', { n: c.s.total, total: duel!.total }) }}</span>
            <span class="rounded-lg bg-af-sable px-3 py-1 text-[15px] md:text-[17px]">{{ $t('factcheck.duel.niveau') }} <strong>{{ $t(`factcheck.niveaux.${c.s.niveau}.nom`) }}</strong></span>
            <template v-for="g in [{ nom: $t('factcheck.duel.choix.afrique'), n: c.s.afrique, sur: resultat.r.sur_afrique }, { nom: $t('factcheck.lieu.afro'), n: c.s.afro, sur: resultat.r.sur_afro }]" :key="g.nom">
              <div v-if="g.sur" class="mt-1 w-full text-start text-[15px] md:text-[17px]">
                <div class="flex flex-wrap justify-between gap-x-2"><span>{{ g.nom }}</span><b>{{ $t('factcheck.bilan.score', { n: g.n, total: g.sur }) }}</b></div>
                <div class="mt-0.5 h-3 overflow-hidden rounded-lg bg-af-bordure"><div class="h-full rounded-lg bg-af-vert" :style="{ width: `${100 * g.n / g.sur}%` }" /></div>
              </div>
            </template>
          </div>
        </div>
        <p class="text-[16px]">{{ $t('factcheck.duel.echelle') }}</p>
        <div class="flex w-full flex-wrap justify-center gap-2.5">
          <FactcheckBouton ton="plein" class="max-sm:w-full" :disabled="envoi" @click="creer({ facon: 'ami', revanche_de: duel!.id })">{{ $t(resultat.ecart ? 'factcheck.duel.revanche' : 'factcheck.duel.belle') }}</FactcheckBouton>
          <FactcheckPartager class="max-sm:w-full" :libelle="$t('factcheck.duel.partager')" :texte="$t('factcheck.duel.message', { a: resultat.cotes[0]!.s.total, b: resultat.cotes[1]!.s.total })" :url="`${site}${URL_FACTCHECK}?vue=duel`" />
          <FactcheckBouton class="max-sm:w-full" @click="aller({ vue: 'duel', duel: null })">{{ $t('factcheck.duel.changer') }}</FactcheckBouton>
        </div>
      </div>
    </FactcheckFete>
  </div>
</template>
