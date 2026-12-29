<script setup lang="ts">
/**
 * « Partager » (maquette librafrica-v2, étape 4) : le document, le pays et le
 * sujet, l'accord. Seul l'auteur dépose (décision du 2026-12-28). Le brouillon
 * reste sur l'appareil, sans le fichier ni aucun courriel.
 */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'
import type { NoticeLibrafrica, TexteAccord } from '~/composables/useDepotLibrafrica'

const { t } = useI18n()
const userStore = useUserStore()
const { redirigerVersConnexion, initAuth } = useAuth()
const { classement, nommer } = useLibrafrica()
const { deposer, lireAccord, lireNotice, mesNotices, langue, messageErreur } = useDepotLibrafrica()
const { lireReconnaissance } = useVieLibrafrica()
/** « C'est mon travail » : la fiche que l'auteur reprend, déjà remplie. Elle ne passe pas par le brouillon. */
const repris = ref('')

const CLE = 'librafrica-brouillon'
const d = reactive({
  qui: '' as '' | 'seul' | 'ensemble' | 'non', sorte: 'fichier' as 'fichier' | 'lien' | 'papier', lien: '', ou_consulter: '',
  titre: '', auteurs: '', annee: String(new Date().getFullYear()), type: 'master', commandee_par: '',
  pays: '', lieu: '', domaine: '', domaine_libre: '', echelle: '', garde_a: '', a_propos: '',
})
const resume = ref(resumeVide())
const choix = ref(choixVides())
const fichier = shallowRef<File | null>(null)
const couverture = shallowRef<File | null>(null)
const nom = ref('')
const courriel = ref('')
const coauteurs = ref('')
const accepte = ref(false)
const pas = ref(1)
const plis = reactive({ minute: false, precisions: false, protege: false })
const exemple = ref(false)
const erreur = ref('')
const enCours = ref(false)

const forme = computed(() => (d.sorte === 'fichier' ? formeDuFichier(fichier.value?.name ?? '') ?? 'pdf' : d.sorte === 'lien' ? 'html' : 'papier'))
const famille = computed(() => classement.value?.types.find(x => x.cle === d.type)?.famille ?? 'diplome')
const commandee = computed(() => famille.value === 'commande')
const oeuvre = computed(() => classement.value?.familles.find(x => x.cle === famille.value)?.rayon === 'oeuvre')
const typesDeFamille = computed(() => classement.value?.types.filter(x => x.famille === famille.value) ?? [])
const couleurFamille = (f: string) => { const l = classement.value?.types.filter(x => x.famille === f) ?? []; return l[1] ?? l[0] }
function choisirFamille(f: string) {
  if (f !== famille.value) d.type = f === 'diplome' ? 'master' : classement.value?.types.find(x => x.famille === f)?.cle ?? 'autre'
}

/** La couverture se dessine avec les réponses. */
const apercu = computed<CarteLibrafrica>(() => ({
  ref: '', cote: null, titre: d.titre, titre_court: null, auteurs: d.auteurs || null, annee: Number(d.annee) || null,
  type: d.type, famille: famille.value, rayon: null, type_document: '', domaine: d.domaine || null, domaine_libre: d.domaine_libre,
  territoires: d.pays ? [d.pays] : [], lieu: d.lieu || null, carte_x: null, carte_y: null, garde_a: d.garde_a || null,
  echelle: null, forme: forme.value, acces: 'fiche', image: null,
}))

// ─── Le brouillon ───────────────────────────────────────────────────────────
const { relierDepot } = useReponsesLibrafrica()
const pret = ref(false)
/** Déposé pour quelqu'un qui le cherche : la personne l'apprend quand le titre est en ligne. */
const pour = ref('')
onMounted(async () => {
  await initAuth()
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  const { pays, domaine, livre, type, recherche } = useRoute().query
  if (typeof recherche === 'string') pour.value = recherche
  if (typeof livre === 'string') {
    try {
      const { fiche } = await lireReconnaissance(livre)
      if (!fiche) { await navigateTo({ path: '/bibliotheque/numerique', query: { reprendre: livre } }, { replace: true }); return }
      const { metiers, annee, probleme, trouve, en_faire, limite, ...reste } = fiche
      Object.assign(d, Object.fromEntries(Object.entries(reste).filter(([, v]) => v)), { annee: annee ? String(annee) : '' })
      resume.value = { probleme: probleme ?? '', trouve: trouve ?? '', en_faire: en_faire ?? '', limite: limite ?? '', metiers }
      if (d.lien) d.sorte = 'lien'
      plis.minute = !!probleme
      repris.value = livre
    }
    catch (e) { erreur.value = messageErreur(e) }
  }
  else try {
    const garde = JSON.parse(localStorage.getItem(CLE) ?? 'null')
    if (garde?.d) {
      Object.assign(d, Object.fromEntries(Object.entries(garde.d).filter(([k]) => k in d)))
      Object.assign(resume.value, garde.resume)
      plis.minute = [resume.value.probleme, resume.value.trouve, resume.value.en_faire].some(Boolean)
    }
  }
  catch { localStorage.removeItem(CLE) }
  // « J'ai un travail » sur une question : son pays et son sujet sont déjà choisis.
  if (typeof type === 'string' && classement.value?.types.some(x => x.cle === type)) d.type = type
  if (typeof pays === 'string' && /^[a-z]{2}$/i.test(pays)) d.pays = pays.toUpperCase()
  if (typeof domaine === 'string' && classement.value?.domaines.some(x => x.cle === domaine)) d.domaine = domaine
  d.auteurs ||= userStore.fullName ?? ''
  nom.value = userStore.fullName ?? ''
  courriel.value = userStore.user?.email ?? ''
  pret.value = true
  if (!repris.value) notices.value = await mesNotices().catch(() => [])
})
watch([d, resume], () => {
  if (pret.value && !repris.value) localStorage.setItem(CLE, JSON.stringify({ d, resume: resume.value }))
}, { deep: true })

// ─── Les notices des dépôts ouverts ─────────────────────────────────────────
const notices = shallowRef<NoticeLibrafrica[]>([])
const lecture = ref(false)
const lu = ref('')
function remplir(n: NoticeLibrafrica) {
  Object.assign(d, { sorte: 'lien', lien: n.lien, titre: n.titre }, n.auteurs && { auteurs: n.auteurs }, n.annee && { annee: String(n.annee) },
    n.type && classement.value?.types.some(x => x.cle === n.type) && { type: n.type }, n.pays?.[0] && { pays: n.pays[0] })
  erreur.value = ''
  lu.value = t('librafrica.notices.rempli', { source: n.source })
}
async function lireLien() {
  lu.value = erreur.value = ''
  if (!d.lien.trim()) { erreur.value = t('librafrica.depot.erreurs.lien'); return }
  lecture.value = true
  try { remplir({ ...await lireNotice(d.lien.trim()), lien: /^https:\/\//.test(d.lien.trim()) ? d.lien.trim() : `https://doi.org/${d.lien.trim().replace(/^doi:\s*/i, '')}` }) }
  catch (e) { erreur.value = messageErreur(e) }
  finally { lecture.value = false }
}

// ─── Le fichier ─────────────────────────────────────────────────────────────
const survole = ref(false)
function prendre(f?: File | null) {
  erreur.value = ''
  if (!f) return
  if (f.size > 50 * 1024 * 1024) { erreur.value = t('librafrica.depot.erreurs.poids'); return }
  if (!formeDuFichier(f.name)) { erreur.value = t('librafrica.depot.erreurs.format'); return }
  fichier.value = f
  if (!d.titre) {
    const m = f.name.replace(/\.[^.]+$/, '').replace(/[_-]+/g, ' ').trim()
    d.titre = m.charAt(0).toUpperCase() + m.slice(1)
  }
}
const poids = (n: number) => (n > 1048576 ? t('librafrica.depot.mo', { n: Math.round(n / 104857.6) / 10 }) : t('librafrica.depot.ko', { n: Math.max(1, Math.round(n / 1024)) }))

// ─── L'accord ───────────────────────────────────────────────────────────────
const accord = shallowRef<TexteAccord | null>(null)
watch([pas, langue], async () => {
  if (pas.value !== 3) return
  accepte.value = false
  try { accord.value = await lireAccord({ ensemble: d.qui === 'ensemble', commandee: commandee.value, langue: langue.value }) }
  catch (e) { erreur.value = messageErreur(e) }
})

// ─── Avancer ────────────────────────────────────────────────────────────────
const COURRIEL = /^\S+@\S+\.\S+$/
function manque(): string {
  if (pas.value === 1) {
    if (!d.qui) return 'qui'
    if (d.sorte === 'lien' && !/^https?:\/\/\S+\.\S+/.test(d.lien.trim())) return 'lien'
    if (d.sorte === 'papier' && !d.ou_consulter.trim()) return 'ou'
    if (d.sorte === 'fichier' && !fichier.value) return 'fichier'
    if (!d.titre.trim()) return 'titre'
    if (commandee.value && !d.commandee_par.trim()) return 'commande'
    if (!d.auteurs.trim()) return 'auteur'
    return d.annee && !/^\d{4}$/.test(d.annee) ? 'annee' : ''
  }
  if (pas.value === 2) {
    if (!d.pays) return 'pays'
    if (!d.domaine) return 'sujet'
    if (d.domaine === 'autre' && !d.domaine_libre.trim()) return 'sujet_libre'
    const p = [resume.value.probleme, resume.value.trouve, resume.value.en_faire].map(x => x.trim())
    if (p.some(Boolean) && p.some(x => x.length < 10)) { plis.minute = true; return 'resume' }
    return ''
  }
  if (d.sorte !== 'papier') {
    if (!choix.value.ouvert_a) return 'acces'
    if (choix.value.ouvert_a === 'date' && !choix.value.ouvert_le) return 'date'
    if (choix.value.ouvert_a === 'personnes' && !choix.value.lecteurs.length) return 'personnes'
  }
  if (!accepte.value) return 'accord'
  if (d.qui === 'ensemble' && !lignesCourriel(coauteurs.value).some(x => COURRIEL.test(x))) return 'coauteurs'
  if (nom.value.trim().length < 3) return 'nom'
  return COURRIEL.test(courriel.value.trim()) ? '' : 'courriel'
}
const titre = ref<HTMLElement>()
async function aller(n: number) {
  pas.value = n
  erreur.value = ''
  await nextTick()
  window.scrollTo(0, 0)
  titre.value?.focus({ preventScroll: true })
}
async function continuer() {
  const m = manque()
  erreur.value = m ? t(`librafrica.depot.erreurs.${m}`) : ''
  if (m) return
  if (pas.value < 3) return aller(pas.value + 1)
  if (!accord.value || enCours.value) return
  enCours.value = true
  const { annee, ...reste } = d
  const envoi = new FormData()
  envoi.append('donnees', JSON.stringify({
    ...(repris.value ? { livre: repris.value } : {}), ...reste, ...resume.value, ...choix.value, annee: Number(annee) || null,
    nom: nom.value, courriel: courriel.value, coauteurs: d.qui === 'ensemble' ? lignesCourriel(coauteurs.value) : [],
    accord: accepte.value, version: accord.value.version, langue: accord.value.langue,
  }))
  if (d.sorte === 'fichier' && fichier.value) envoi.append('fichier', fichier.value)
  if (couverture.value) envoi.append('couverture', couverture.value)
  try {
    const { numero } = await deposer(envoi)
    if (pour.value) await relierDepot(pour.value, numero).catch(() => null)
    pret.value = false
    if (!repris.value) localStorage.removeItem(CLE)
    clearNuxtData(cle => cle.startsWith('librafrica-'))
    await navigateTo({ path: '/bibliotheque/numerique', query: { depot: numero, merci: '1' } }, { replace: true })
  }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}

const QUI = [['seul', 'seul'], ['ensemble', 'ensemble'], ['non', 'courrier']] as const
const SORTES = [['fichier', 'deposer'], ['lien', 'lien'], ['papier', 'forme-papier']] as const
const PAS = [['document', 'forme-pdf'], ['pays', 'epingle'], ['accord', 'signer']] as const
</script>

<template>
  <div class="mx-auto grid w-full max-w-[1160px] items-start gap-x-[60px] px-4 pt-8 pb-14 md:px-6 md:pt-10" :class="d.qui === 'non' ? 'lg:grid-cols-[minmax(0,760px)]' : 'lg:grid-cols-[minmax(0,1fr)_300px]'">
    <form class="min-w-0" novalidate @submit.prevent="continuer">
      <ol class="mb-7 grid max-w-[620px] grid-cols-3" :aria-label="t('librafrica.depot.etape', { n: pas })">
        <li v-for="([k, icone], i) in PAS" :key="k" class="relative grid justify-items-center gap-2 text-center" :class="i + 1 === pas ? 'font-semibold text-af-chocolat-fonce' : 'text-af-atone'" :aria-current="i + 1 === pas ? 'step' : undefined">
          <span v-if="i" class="absolute start-[calc(-50%+30px)] end-[calc(50%+30px)] top-[22px] border-t-3 border-dotted" :class="i + 1 <= pas ? 'border-af-vert' : 'border-af-atone-2'" aria-hidden="true" />
          <i class="grid size-[42px] place-items-center rounded-full border md:size-12" :class="i + 1 < pas ? 'border-af-vert bg-af-vert text-af-surface' : i + 1 === pas ? 'border-af-chocolat bg-af-chocolat text-af-surface outline-6 outline-af-chocolat/20' : 'border-af-atone-2 bg-af-surface'"><LibrafricaIcone :nom="i + 1 < pas ? 'coche' : icone" class="size-[23px]" /></i>
          <span :class="{ 'max-md:sr-only': i + 1 !== pas }" class="text-[15px] whitespace-nowrap md:text-[16px]">{{ t(`librafrica.depot.pas.${k}`) }}</span>
        </li>
      </ol>
      <h1 ref="titre" tabindex="-1" class="mb-[22px] font-(family-name:--font-af-titre) text-[clamp(34px,4.2vw,50px)] leading-tight text-af-chocolat-fonce focus:outline-none">{{ t(`librafrica.depot.h1.${pas}`) }}</h1>

      <!-- 1. Le document -->
      <template v-if="pas === 1">
        <fieldset :class="BLOC_LIBRAFRICA">
          <legend class="sr-only">{{ t('librafrica.depot.etes_vous') }}</legend>
          <h2 aria-hidden="true">{{ t('librafrica.depot.etes_vous') }}</h2>
          <div class="grid gap-3 md:grid-cols-3">
            <label v-for="[k, icone] in QUI" :key="k" class="relative grid cursor-pointer grid-cols-[52px_1fr] items-center gap-x-3.5 gap-y-[3px] rounded-lg border-2 px-3.5 py-3 has-focus-visible:outline-3 has-focus-visible:outline-offset-3 has-focus-visible:outline-af-chocolat md:grid-cols-1 md:content-start md:justify-items-center md:py-5 md:text-center" :class="d.qui === k ? 'border-af-or bg-af-or' : 'border-transparent bg-af-fond hover:border-af-atone-2'">
              <input v-model="d.qui" type="radio" name="qui" :value="k" class="sr-only">
              <i class="row-span-2 grid size-[52px] place-items-center rounded-full bg-af-surface text-af-chocolat md:row-span-1 md:mb-[7px] md:size-[60px]"><LibrafricaIcone :nom="icone" class="size-[31px]" /></i>
              <b class="self-end font-(family-name:--font-af-titre) text-[21px] leading-tight font-normal text-af-chocolat-fonce">{{ t(`librafrica.depot.qui.${k}`) }}</b>
              <small class="self-start text-[16px] leading-[1.3]" :class="d.qui === k ? 'text-af-encre' : 'text-af-atone'">{{ t(`librafrica.depot.qui_texte.${k}`) }}</small>
            </label>
          </div>
        </fieldset>

        <template v-if="d.qui !== 'non'">
          <section v-if="notices.length" :class="BLOC_LIBRAFRICA">
            <h2>{{ t('librafrica.notices.de_vous', notices.length) }}</h2>
            <p class="-mt-2 mb-4 text-af-atone">{{ t('librafrica.notices.de_vous_texte') }}</p>
            <ul class="grid gap-3">
              <li v-for="n in notices" :key="n.lien" class="flex flex-wrap items-center justify-between gap-x-5 gap-y-3 rounded-lg bg-af-fond px-[18px] py-3.5">
                <span class="min-w-0 flex-1 basis-64"><a :href="n.lien" target="_blank" rel="noopener" class="font-semibold underline underline-offset-3 wrap-anywhere hover:text-af-chocolat">{{ n.titre }}</a><small class="block text-[16px] text-af-atone">{{ [n.annee, n.etablissement, n.source].filter(Boolean).join(', ') }}</small></span>
                <button type="button" :class="BOUTON_LIBRAFRICA" :aria-pressed="d.lien === n.lien" @click="remplir(n)">{{ t(d.lien === n.lien ? 'librafrica.notices.choisi' : 'librafrica.notices.oui') }}</button>
              </li>
            </ul>
          </section>
          <section :class="BLOC_LIBRAFRICA">
            <h2>{{ t('librafrica.depot.votre_document') }}</h2>
            <div class="mb-4 grid grid-cols-3 gap-2" role="group" :aria-label="t('librafrica.depot.comment')">
              <button v-for="[k, icone] in SORTES" :key="k" type="button" class="flex min-h-14 flex-col items-center justify-center gap-1.5 rounded-lg bg-af-fond px-1 py-3 font-(family-name:--font-af-titre) text-[17px] leading-tight text-af-chocolat-fonce hover:bg-af-sable aria-pressed:bg-af-or md:flex-row md:gap-2.5 md:p-2 md:text-[19px]" :aria-pressed="d.sorte === k" @click="d.sorte = k"><LibrafricaIcone :nom="icone" />{{ t(`librafrica.depot.sorte.${k}`) }}</button>
            </div>
            <label v-if="d.sorte === 'papier'" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.ou_consulter') }}<input v-model="d.ou_consulter" maxlength="200" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.depot.ou_place')"></label>
            <div v-else-if="d.sorte === 'lien'"><label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.adresse') }}<input v-model="d.lien" type="url" inputmode="url" maxlength="500" dir="ltr" :class="CHAMP_LIBRAFRICA" placeholder="https://" @keydown.enter.prevent="lireLien"></label>
              <button type="button" class="mt-3.5" :class="BOUTON_LIBRAFRICA" :disabled="lecture" @click="lireLien">{{ t(lecture ? 'librafrica.notices.lecture' : 'librafrica.notices.lire') }}</button>
              <p class="mt-2.5 text-[16px] text-af-atone">{{ t('librafrica.notices.depots') }}</p></div>
            <label
              v-else class="relative flex cursor-pointer items-center gap-[15px] rounded-lg border-2 px-4 py-5 has-focus-visible:outline-3 has-focus-visible:outline-offset-3 has-focus-visible:outline-af-chocolat md:gap-[22px] md:px-7 md:py-[26px]"
              :class="fichier ? 'border-af-vert bg-af-vert/10' : ['border-dashed border-af-or hover:bg-af-or/30', survole ? 'bg-af-or/30' : 'bg-af-sable']"
              @dragover.prevent="survole = true" @dragleave="survole = false" @drop.prevent="survole = false; prendre($event.dataTransfer?.files[0])"
            >
              <input type="file" class="sr-only" accept=".pdf,.doc,.docx,.odt,.rtf,.epub,.jpg,.jpeg,.png,.webp,.mp3,.m4a,.ogg,.wav" @change="prendre(($event.target as HTMLInputElement).files?.[0])">
              <i class="grid size-14 shrink-0 place-items-center rounded-full md:size-[72px]" :class="fichier ? 'bg-af-vert text-af-surface' : 'bg-af-or text-af-encre'"><LibrafricaIcone :nom="fichier ? 'coche' : 'deposer'" class="size-8 md:size-9" /></i>
              <span class="min-w-0"><b class="block font-(family-name:--font-af-titre) text-[21px] leading-tight font-normal text-af-chocolat-fonce [overflow-wrap:anywhere] md:text-[25px]">{{ fichier?.name ?? t('librafrica.depot.glissez') }}</b><small class="text-[17px] text-af-atone">{{ fichier ? t('librafrica.depot.changer_fichier', { forme: t(`librafrica.formes.${forme}`), poids: poids(fichier.size) }) : t('librafrica.depot.touchez') }}</small></span>
            </label>
          </section>

          <p role="status" class="mb-5 font-semibold text-af-vert empty:hidden">{{ lu }}</p>

          <section :class="BLOC_LIBRAFRICA">
            <h2>{{ t('librafrica.depot.quel_genre') }}</h2>
            <div class="mb-4 grid grid-cols-2 gap-2.5 md:grid-cols-4" role="group" :aria-label="t('librafrica.depot.quel_genre')">
              <button v-for="f in classement?.familles ?? []" :key="f.cle" type="button" class="grid content-start justify-items-center gap-2.5 rounded-lg border-2 border-transparent bg-af-fond px-2 pt-4 pb-3 text-center text-[16px] leading-tight font-semibold hover:border-af-atone-2 aria-pressed:border-af-chocolat aria-pressed:bg-af-sable" :aria-pressed="famille === f.cle" @click="choisirFamille(f.cle)">
                <svg viewBox="0 0 40 48" class="h-[50px] w-[42px]" aria-hidden="true"><rect x="3" y="2" width="34" height="44" rx="4" :fill="couleurFamille(f.cle)?.fond" stroke="var(--color-af-atone-2)" /><path d="M9 2v44" stroke="var(--color-af-surface)" stroke-width="3" opacity=".35" /><path d="M15 14h15M15 20h10" :stroke="couleurFamille(f.cle)?.carte" stroke-width="2.5" stroke-linecap="round" /></svg>{{ nommer('familles', f.cle) }}
              </button>
            </div>
            <div class="flex flex-wrap gap-2" role="group" :aria-label="nommer('familles', famille)">
              <button v-for="x in typesDeFamille" :key="x.cle" type="button" :class="PASTILLE_LIBRAFRICA" :aria-pressed="d.type === x.cle" @click="d.type = x.cle">{{ nommer('types', x.cle) }}</button>
            </div>
          </section>

          <section :class="BLOC_LIBRAFRICA">
            <div class="mb-3 flex flex-wrap items-baseline justify-between gap-x-4"><h2 class="font-(family-name:--font-af-titre) text-[25px] leading-tight text-af-chocolat-fonce md:text-[28px]">{{ t('librafrica.depot.titre_auteur') }}</h2><button type="button" class="min-h-11 font-semibold text-af-chocolat underline underline-offset-4" :aria-expanded="exemple" @click="exemple = !exemple">{{ t(exemple ? 'librafrica.depot.exemple_cacher' : 'librafrica.depot.exemple') }}</button></div>
            <p v-if="exemple" class="mb-[18px] rounded-lg bg-af-sable px-[18px] py-3.5 leading-[1.5]">{{ t('librafrica.depot.exemple_texte') }}</p>
            <label class="mb-[18px]" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.titre') }}<input v-model="d.titre" maxlength="500" class="mt-1 block min-h-[60px] w-full border-b-3 border-af-chocolat bg-transparent px-0.5 pt-2.5 pb-3 text-[23px] text-af-chocolat-fonce placeholder:text-[18px] placeholder:text-af-atone focus:outline-3 focus:outline-af-or md:text-[27px] md:placeholder:text-[22px]" :placeholder="t('librafrica.depot.titre_place')"></label>
            <label v-if="commandee" class="mb-[18px]" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.commandee') }}<input v-model="d.commandee_par" maxlength="200" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.depot.commandee_place')"></label>
            <div class="grid grid-cols-[minmax(0,1fr)_110px] gap-[18px] md:grid-cols-[minmax(0,1fr)_150px]">
              <label :class="INTITULE_LIBRAFRICA">{{ t(commandee ? 'librafrica.depot.auteur_etude' : 'librafrica.depot.auteur') }}<input v-model="d.auteurs" maxlength="300" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.depot.auteur_place')"></label>
              <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.annee') }}<input v-model="d.annee" inputmode="numeric" maxlength="4" :class="CHAMP_LIBRAFRICA"></label>
            </div>
          </section>
        </template>
      </template>

      <!-- 2. Le pays et le sujet -->
      <template v-else-if="pas === 2">
        <section :class="BLOC_LIBRAFRICA">
          <h2>{{ t('librafrica.depot.quel_pays') }}</h2>
          <div class="grid gap-[18px] md:grid-cols-2">
            <div><span :class="INTITULE_LIBRAFRICA">{{ t(d.echelle === 'plusieurs' ? 'librafrica.depot.pays_principal' : 'librafrica.depot.pays_nom') }}</span><LibrafricaChoixPays v-model="d.pays" class="mt-2" obligatoire /></div>
            <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.region') }} <small class="font-af text-[16px]">{{ t('librafrica.depot.facultatif') }}</small><input v-model="d.lieu" maxlength="120" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.depot.tout_le_pays')"></label>
          </div>
        </section>
        <section :class="BLOC_LIBRAFRICA">
          <h2>{{ t('librafrica.depot.quel_sujet') }}</h2>
          <div class="grid grid-cols-2 gap-2.5 md:grid-cols-3" role="group" :aria-label="t('librafrica.depot.quel_sujet')">
            <button v-for="x in classement?.domaines ?? []" :key="x.cle" type="button" class="flex min-h-[70px] flex-col items-center gap-3 rounded-lg bg-af-fond px-1.5 py-3.5 text-center text-[16px] leading-tight font-semibold last:col-span-full last:justify-center hover:bg-af-sable aria-pressed:bg-af-chocolat aria-pressed:text-af-surface md:flex-row md:p-3 md:text-start" :aria-pressed="d.domaine === x.cle" @click="d.domaine = x.cle"><i class="grid size-11 shrink-0 place-items-center rounded-full bg-af-surface text-af-chocolat"><LibrafricaIcone :nom="x.cle" /></i>{{ nommer('domaines', x.cle) }}</button>
          </div>
          <label v-if="d.domaine === 'autre'" class="mt-[18px]" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.lequel') }}<input v-model="d.domaine_libre" maxlength="80" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.depot.lequel_place')"></label>
        </section>
        <LibrafricaDepotPli v-model="plis.minute" :titre="t('librafrica.depot.minute')" :texte="t('librafrica.depot.minute_texte')"><LibrafricaDepotResume v-model="resume" :sorte="oeuvre ? 'oeuvre' : commandee ? 'commande' : 'travail'" /></LibrafricaDepotPli>
        <LibrafricaDepotPli v-model="plis.precisions" :titre="t('librafrica.depot.precisions')" :texte="t('librafrica.depot.precisions_texte')">
          <h3 class="mb-3 font-(family-name:--font-af-titre) text-[21px] text-af-chocolat-fonce">{{ t('librafrica.depot.il_parle_de') }}</h3>
          <div class="flex flex-wrap gap-2" role="group" :aria-label="t('librafrica.depot.il_parle_de')">
            <button v-for="k in ECHELLES_LIBRAFRICA" :key="k" type="button" :class="PASTILLE_LIBRAFRICA" :aria-pressed="d.echelle === k" @click="d.echelle = d.echelle === k ? '' : k">{{ t(`librafrica.echelles.${k}`) }}</button>
          </div>
          <label class="mt-5" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.garde') }}<input v-model="d.garde_a" maxlength="120" list="librafrica-villes" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.depot.garde_place')"></label>
          <datalist id="librafrica-villes"><option v-for="v in Object.keys(VILLES_LIBRAFRICA).sort()" :key="v" :value="v" /></datalist>
          <label class="mt-5" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.a_propos') }}<textarea v-model="d.a_propos" rows="3" maxlength="1500" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.depot.a_propos_place')" /></label>
          <label class="mt-5" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.couverture') }}<input type="file" accept="image/jpeg,image/png,image/webp" :class="CHAMP_LIBRAFRICA" class="cursor-pointer file:me-3 file:rounded file:bg-af-or file:px-3 file:py-1 file:font-semibold file:text-af-chocolat-fonce" @change="couverture = ($event.target as HTMLInputElement).files?.[0] ?? null"></label>
        </LibrafricaDepotPli>
      </template>

      <!-- 3. Votre accord -->
      <template v-else>
        <LibrafricaDepotChoix v-model="choix" :papier="d.sorte === 'papier'" :forme="forme" />
        <section :class="BLOC_LIBRAFRICA">
          <h2>{{ t('librafrica.depot.votre_accord') }}</h2>
          <LibrafricaDepotClauses v-if="accord" v-model="accepte" :clauses="accord.clauses" />
          <label v-if="d.qui === 'ensemble'" class="mb-[18px]" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.coauteurs') }}<textarea v-model="coauteurs" rows="2" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.depot.courriels_place')" /></label>
          <div class="grid gap-[18px] md:grid-cols-2">
            <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.nom_complet') }} <small class="font-af text-[16px]">{{ t('librafrica.depot.vaut_signature') }}</small><input v-model="nom" maxlength="160" autocomplete="name" class="mt-2 block min-h-14 w-full border-b-3 border-af-chocolat bg-transparent px-[18px] text-[21px] focus:outline-3 focus:outline-af-or"></label>
            <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.votre_courriel') }}<input v-model="courriel" type="email" maxlength="254" autocomplete="email" :class="CHAMP_LIBRAFRICA"></label>
          </div>
          <LibrafricaDepotPli v-if="accord" v-model="plis.protege" dans class="!mt-[30px]" :titre="t('librafrica.depot.protege')" :texte="t('librafrica.depot.protege_texte')">
            <ul class="grid gap-2.5 text-[17px] leading-[1.4]"><li v-for="p in accord.protections" :key="p" class="flex gap-3"><LibrafricaIcone nom="coche" class="mt-px size-[22px] text-af-vert" />{{ p }}</li></ul>
          </LibrafricaDepotPli>
        </section>
      </template>

      <template v-if="d.qui !== 'non'">
        <p v-if="erreur" role="alert" class="mb-4 rounded-lg border border-af-faux bg-af-surface px-[18px] py-3 font-semibold text-af-faux">{{ erreur }}</p>
        <div class="flex flex-wrap gap-3">
          <button v-if="pas > 1" type="button" :class="BOUTON_LIBRAFRICA" :disabled="enCours" @click="aller(pas - 1)">{{ t('commun.actions.retour') }}</button>
          <button :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t(enCours ? 'librafrica.depot.envoi' : pas < 3 ? 'librafrica.depot.continuer' : 'librafrica.depot.je_signe') }}</button>
        </div>
      </template>
    </form>
    <!-- Hors du formulaire : l'invitation a le sien. -->
    <LibrafricaDepotInviter v-if="d.qui === 'non'" />
    <aside v-else class="sticky top-[calc(var(--spacing-af-barre)+100px)] hidden lg:block"><LibrafricaCouverture :titre="apercu" /><p class="mt-3 text-[16px] text-af-atone">{{ t('librafrica.depot.se_dessine') }}</p></aside>
  </div>
</template>
