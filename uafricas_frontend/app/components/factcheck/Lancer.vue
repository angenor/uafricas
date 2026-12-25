<script setup lang="ts">
/**
 * « Lancer mon sujet » : cinq étapes courtes. Le serveur contrôle la réponse
 * avant toute parution ; sa couleur (vert, orange, rouge) décide de la fin.
 */
import type { ControleSujet, CorpsSujet, DepartSujet, Sujet } from '~/composables/useAfrofactcheck'
import type { Cercle } from '~/composables/usePublications'
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'

const props = defineProps<{ depart?: DepartSujet, corrige?: Sujet | null }>()
const emit = defineEmits<{ close: [], voir: [id: string] }>()
const { t } = useI18n()
const { localeIntl } = useFormatLocale()
const api = useAfrofactcheck()
const { nom } = useEcranFactcheck()
const { exigerCompte, ouvrirFiche } = useContexteFactcheck()
const site = (useRuntimeConfig().public.siteUrl as string) || 'https://www.africans-world.org'

const etape = ref(1)
const d0 = props.depart
const f = reactive({
  phrase: props.corrige?.phrase ?? d0?.phrase ?? '',
  portee: (props.corrige?.portee ?? (d0?.afro ? 'afrodescendants' : d0?.pays ? 'pays' : 'continent')) as CorpsSujet['portee'],
  pays: (props.corrige?.pays[0] ?? d0?.pays ?? null) as string | null,
  theme: props.corrige?.theme ?? d0?.theme ?? 'Histoire',
  facon: (props.corrige?.facon ?? d0?.facon ?? 'vote') as Facon,
  reponse: null as CorpsSujet['reponse'] | null,
  mot_faux: '', mot_juste: '', explication: '', source: '',
  cible: 'tous' as CorpsSujet['cible'],
  cercle: null as string | null,
})
// Corriger : l'auteur retrouve ce qu'il avait écrit.
onMounted(async () => {
  if (!props.corrige) return
  const v = await api.reponse(props.corrige.id).catch(() => null)
  if (!v) return
  if (v.verdict === 'vrai' || v.verdict === 'faux') f.reponse = v.verdict
  Object.assign(f, { explication: v.reponse ?? '', source: v.source_lien ?? '', mot_faux: v.mot?.morceaux[v.mot.faux] ?? '', mot_juste: v.mot?.juste ?? '' })
})
const longueur = computed(() => f.phrase.trim().length)

// ── Déjà vérifié ? ──
const proche = shallowRef<Sujet | null>(null)
let attente: ReturnType<typeof setTimeout> | undefined
let tour = 0
watch(() => f.phrase, (p) => {
  clearTimeout(attente)
  const n = ++tour
  if (p.trim().length < 10) { proche.value = null; return }
  attente = setTimeout(async () => {
    const s = await api.proche(p.trim()).catch(() => null)
    if (n === tour) proche.value = s
  }, 450)
}, { immediate: import.meta.client })
onBeforeUnmount(() => clearTimeout(attente))

// ── Pays ──
const qPays = ref(f.pays ? nom(f.pays) : '')
const candidats = computed(() => f.portee === 'afrodescendants' ? PAYS_DIASPORA : PAYS_AFRICAINS_ISO2)
const sansAccent = (x: string) => x.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase()
const suggestions = computed(() => {
  const q = sansAccent(qPays.value.trim())
  return candidats.value.map(iso => ({ iso, nom: nom(iso) }))
    .filter(p => p.iso !== f.pays && (!q || (f.pays && nom(f.pays) === qPays.value) || sansAccent(p.nom).includes(q)))
    .sort((a, b) => a.nom.localeCompare(b.nom, localeIntl.value)).slice(0, 6)
})
const choisirPays = (iso: string) => { f.pays = iso; qPays.value = nom(iso) }
watch(qPays, (q) => {
  const exact = candidats.value.find(i => sansAccent(nom(i)) === sansAccent(q.trim()))
  f.pays = exact ?? null
})
const choisirPortee = (p: CorpsSujet['portee']) => { f.portee = p; f.pays = null; qPays.value = '' }

// ── Groupes ──
const cercles = ref<Cercle[]>([])
const { cercles: lireCercles } = usePublications()
watch(() => f.cible, async (c) => {
  if (c === 'groupe' && !cercles.value.length) {
    cercles.value = await lireCercles().catch(() => [])
    f.cercle = cercles.value[0]?.id ?? null
  }
})

const pret = computed(() => ({
  1: longueur.value >= 10 && (f.portee !== 'pays' || !!f.pays),
  2: !!f.facon,
  3: !!f.reponse && f.explication.trim().length >= 10 && (!f.source.trim() || /^https:\/\/\S+\.\S+/.test(f.source.trim()))
    && (f.facon !== 'mot' || (f.reponse === 'faux' && !!f.mot_juste.trim() && !!f.mot_faux.trim() && f.phrase.toLowerCase().includes(f.mot_faux.trim().toLowerCase()))),
  4: f.cible !== 'groupe' || !!f.cercle,
}[etape.value] ?? false))
// « Le mot qui ment » suppose une phrase fausse.
watch(() => f.facon, (x) => { if (x === 'mot') f.reponse = 'faux' }, { immediate: true })

const controle = shallowRef<ControleSujet | null>(null)
const envoi = ref(false)
const erreur = ref('')
const contestee = ref(false)
const idSujet = ref(props.corrige?.id ?? null)

async function avancer() {
  if (!pret.value || envoi.value) return
  if (etape.value < 4) { etape.value++; return }
  if (!exigerCompte()) return
  envoi.value = true
  erreur.value = ''
  const corps: CorpsSujet = {
    ...f, phrase: f.phrase.trim(), reponse: f.reponse!, explication: f.explication.trim(), source: f.source.trim() || null,
    pays: f.portee === 'continent' ? null : f.pays,
    mot_faux: f.facon === 'mot' ? f.mot_faux.trim() : null, mot_juste: f.facon === 'mot' ? f.mot_juste.trim() : null,
  }
  try {
    controle.value = idSujet.value ? await api.corriger(idSujet.value, corps) : await api.lancer(corps)
    idSujet.value = controle.value.id
    contestee.value = false
    etape.value = 5
  }
  catch (e) { erreur.value = messageErreur(e, t('factcheck.commun.erreur')) }
  finally { envoi.value = false }
}
async function contester() {
  if (!controle.value || contestee.value) return
  try { await api.relecture(controle.value.id); contestee.value = true }
  catch (e) { erreur.value = messageErreur(e, t('factcheck.commun.erreur')) }
}
const titre = computed(() => etape.value < 5
  ? t(`factcheck.lancer.etapes.${etape.value}`)
  : t(`factcheck.lancer.fin.${controle.value!.couleur}.titre`))
const POINTS = { vert: 'bg-af-vert', orange: 'bg-af-orange', rouge: 'bg-af-tampon' }
const controles = computed(() => controle.value
  ? [
      { nom: t('factcheck.lancer.votre_reponse'), texte: t(`factcheck.verdict.${f.reponse}`), point: 'bg-af-indigo' },
      { nom: t('factcheck.lancer.votre_source'), texte: t(controle.value.a_source ? 'factcheck.lancer.source_recue' : 'factcheck.lancer.source_absente'), point: controle.value.a_source ? POINTS.vert : POINTS.orange },
      { nom: t('factcheck.lancer.comparaison'), texte: controle.value.preuve?.verdict && controle.value.couleur === 'rouge' ? t('factcheck.lancer.jumeau_dit', { verdict: t(`factcheck.verdict.${controle.value.preuve.verdict}`) }) : t(`factcheck.lancer.fin.${controle.value.couleur}.comparaison`), point: POINTS[controle.value.couleur] },
    ]
  : [])
const bilan = computed(() => !controle.value ? '' : controle.value.couleur === 'vert' ? t(f.facon === 'vote' ? 'factcheck.lancer.fin.vert.vote' : 'factcheck.lancer.fin.vert.pret') : t(`factcheck.lancer.fin.${controle.value.couleur}.aide`))
const option = (actif: boolean) => ['flex w-full items-center gap-4 rounded-lg border-2 px-4 py-3 text-start transition-colors duration-150', actif ? 'border-af-chocolat bg-af-fond' : 'border-af-bordure hover:border-af-chocolat']
const champ = 'mt-1.5 block w-full rounded-lg border-2 border-af-chocolat/40 bg-af-surface px-3.5 py-2.5 text-[18px] font-normal placeholder:text-af-atone focus-visible:border-af-chocolat'
const PORTEES = [{ cle: 'continent', icone: 'fa-earth-africa' }, { cle: 'pays', icone: 'fa-location-dot' }, { cle: 'afrodescendants', icone: 'fa-globe' }] as const
</script>

<template>
  <AfricansModale :model-value="true" :titre="titre" ton="vert" @update:model-value="emit('close')">
    <ol class="flex items-center gap-1.5" :aria-label="$t('factcheck.lancer.avancee', { n: etape })">
      <li v-for="n in 5" :key="n" class="flex items-center gap-1.5" :class="n < 5 ? 'flex-1' : ''"><span class="size-4 shrink-0 rounded-full" :class="n <= etape ? 'bg-af-chocolat' : 'bg-af-bordure'" /><span v-if="n < 5" class="h-1 flex-1 rounded-sm bg-af-bordure" /></li>
    </ol>

    <form class="mt-5 flex flex-col gap-5 text-[17px]/[1.45] text-af-encre" @submit.prevent="avancer">
      <template v-if="etape === 1">
        <label class="font-bold">{{ $t('factcheck.lancer.phrase') }}
          <textarea v-model="f.phrase" rows="3" maxlength="200" :class="champ" :placeholder="$t('factcheck.lancer.phrase_aide')" />
          <span class="text-[15px] font-normal text-af-atone">{{ longueur < 10 ? $t('factcheck.lancer.minimum') : $t('factcheck.lancer.compte', { n: longueur }) }}</span>
        </label>
        <button v-if="proche" type="button" :class="option(false)" @click="ouvrirFiche(proche)">
          <span><strong class="text-af-chocolat">{{ $t('factcheck.lancer.deja') }}</strong><br>« <bdi>{{ proche.phrase }}</bdi> »</span>
        </button>
        <fieldset>
          <legend class="font-bold">{{ $t('factcheck.lancer.de_qui') }}</legend>
          <div class="mt-2 grid grid-cols-3 gap-2.5">
            <button v-for="p in PORTEES" :key="p.cle" type="button" :aria-pressed="f.portee === p.cle" class="flex min-h-24 flex-col items-center justify-center gap-2 rounded-lg border-2 px-1.5 text-center text-[15px]/[1.2] font-bold transition-colors duration-150 md:text-[17px]" :class="f.portee === p.cle ? 'border-af-chocolat bg-af-fond text-af-chocolat' : 'border-af-bordure hover:border-af-chocolat'" @click="choisirPortee(p.cle)">
              <font-awesome-icon :icon="`fa-solid ${p.icone}`" class="text-[30px] text-af-chocolat" />{{ $t(`factcheck.lancer.portee.${p.cle}`) }}
            </button>
          </div>
        </fieldset>
        <div v-if="f.portee !== 'continent'">
          <label class="font-bold">{{ $t(f.portee === 'pays' ? 'factcheck.lancer.quel_pays' : 'factcheck.lancer.pays_afro') }}
            <input v-model="qPays" autocomplete="off" :class="champ" :placeholder="$t('factcheck.lancer.pays_aide')">
          </label>
          <div class="mt-2 flex flex-wrap gap-2">
            <button v-for="p in suggestions" :key="p.iso" type="button" class="flex min-h-11 items-center gap-2 rounded-lg border border-af-bordure px-3 text-[16px] font-bold hover:border-af-chocolat" @click="choisirPays(p.iso)"><FactcheckDrapeau :iso="p.iso" />{{ p.nom }}</button>
          </div>
        </div>
        <fieldset>
          <legend class="font-bold">{{ $t('factcheck.lancer.theme') }}</legend>
          <div class="mt-2 grid grid-cols-2 gap-2.5 sm:grid-cols-3"><FactcheckTheme v-for="x in THEMES_FACTCHECK" :key="x.cle" :theme="x.cle" :actif="f.theme === x.cle" @choisir="f.theme = x.cle" /></div>
        </fieldset>
      </template>

      <fieldset v-else-if="etape === 2" class="flex flex-col gap-2.5">
        <legend class="mb-2 font-bold">{{ $t('factcheck.lancer.facon') }}</legend>
        <button v-for="x in FACONS" :key="x" type="button" :aria-pressed="f.facon === x" :class="option(f.facon === x)" @click="f.facon = x">
          <img :src="iconeJeu(x)" alt="" class="size-12 shrink-0"><span><span class="block font-(family-name:--font-af-titre) text-[21px]/[1.2]">{{ $t(`factcheck.jeux.${x}.nom`) }}</span>{{ $t(`factcheck.jeux.${x}.lancer`) }}</span>
        </button>
      </fieldset>

      <template v-else-if="etape === 3">
        <p class="font-(family-name:--font-af-titre) text-[23px]/[1.25]">« <bdi>{{ f.phrase.trim() }}</bdi> »</p>
        <fieldset>
          <legend class="mb-2 font-bold">{{ $t('factcheck.lancer.bonne_reponse') }}</legend>
          <FactcheckVraiFaux :choisi="f.reponse" @choisir="c => { if (f.facon !== 'mot') f.reponse = c }" />
          <p v-if="f.facon === 'mot'" class="mt-2 text-[15px] text-af-atone">{{ $t('factcheck.lancer.mot_faux_seul') }}</p>
        </fieldset>
        <div v-if="f.facon === 'mot'" class="grid gap-3 sm:grid-cols-2">
          <label class="font-bold">{{ $t('factcheck.lancer.mot_faux') }}<input v-model="f.mot_faux" maxlength="60" :class="champ"></label>
          <label class="font-bold">{{ $t('factcheck.lancer.mot_juste') }}<input v-model="f.mot_juste" maxlength="60" :class="champ"></label>
          <p v-if="f.mot_faux.trim() && !f.phrase.toLowerCase().includes(f.mot_faux.trim().toLowerCase())" class="text-[15px] font-semibold text-af-faux sm:col-span-2" role="alert">{{ $t('factcheck.lancer.mot_absent') }}</p>
        </div>
        <label class="font-bold">{{ $t('factcheck.lancer.expliquez') }}<textarea v-model="f.explication" rows="2" maxlength="300" :class="champ" /></label>
        <label class="font-bold">{{ $t('factcheck.lancer.source') }}<input v-model="f.source" type="url" maxlength="500" placeholder="https://" dir="ltr" :class="champ">
          <span class="text-[15px] font-normal text-af-atone">{{ $t('factcheck.lancer.source_aide') }}</span></label>
      </template>

      <fieldset v-else-if="etape === 4" class="flex flex-col gap-2.5">
        <legend class="mb-2 font-bold">{{ $t('factcheck.lancer.invites') }}</legend>
        <button v-for="c in (['tous', 'amis', 'groupe'] as const)" :key="c" type="button" :aria-pressed="f.cible === c" :class="option(f.cible === c)" @click="f.cible = c">
          <span><span class="block font-(family-name:--font-af-titre) text-[21px]/[1.2]">{{ $t(`factcheck.lancer.cible.${c}.nom`) }}</span>{{ $t(`factcheck.lancer.cible.${c}.texte`) }}</span>
        </button>
        <label v-if="f.cible === 'groupe' && cercles.length" class="font-bold">{{ $t('factcheck.lancer.quel_groupe') }}
          <select v-model="f.cercle" :class="champ"><option v-for="c in cercles" :key="c.id" :value="c.id">{{ c.nom }}</option></select>
        </label>
        <p v-else-if="f.cible === 'groupe'" class="text-[16px]">{{ $t('factcheck.lancer.sans_groupe') }}</p>
        <p class="mt-1 rounded-lg bg-af-fond p-3.5 text-[16px]">{{ $t('factcheck.lancer.controle_aide') }}</p>
      </fieldset>

      <div v-else-if="controle" class="flex flex-col gap-4" aria-live="polite">
        <div class="flex items-center gap-5 rounded-lg p-5" :class="controle.couleur === 'rouge' ? 'bg-af-sable' : 'bg-af-fond'">
          <FilAnimal :nom="controle.couleur === 'vert' ? 'fierte' : controle.couleur === 'orange' ? 'bravo' : 'bizarre'" :taille="86" />
          <div><p class="font-bold" :class="{ vert: 'text-af-vert', orange: 'text-af-chocolat-fonce', rouge: 'text-af-tampon' }[controle.couleur]">{{ $t('factcheck.lancer.controle') }}</p><p class="font-(family-name:--font-af-titre) text-[23px]/[1.2] md:text-[27px]/[1.2]">{{ $t(`factcheck.lancer.fin.${controle.couleur}.avis`) }}</p></div>
        </div>
        <p class="font-(family-name:--font-af-titre) text-[21px]/[1.25]">« <bdi>{{ f.phrase.trim() }}</bdi> »</p>
        <ul class="flex flex-col gap-2"><li v-for="c in controles" :key="c.nom" class="flex items-baseline gap-3"><span class="size-3.5 shrink-0 rounded-full" :class="c.point" aria-hidden="true" /><span><strong>{{ c.nom }}</strong> {{ c.texte }}</span></li></ul>
        <p v-if="controle.preuve?.source_lien"><strong>{{ $t('factcheck.lancer.source_trouvee') }}</strong> <a :href="controle.preuve.source_lien" target="_blank" rel="noopener noreferrer nofollow" class="font-bold text-af-chocolat underline">{{ controle.preuve.source_nom || controle.preuve.source_lien }}</a></p>
        <p><template v-if="controle.couleur === 'rouge' && controle.preuve?.reponse"><bdi>{{ controle.preuve.reponse }}</bdi> </template>{{ bilan }}</p>
        <div class="flex flex-wrap gap-2.5">
          <template v-if="controle.couleur === 'rouge'">
            <FactcheckBouton ton="plein" :disabled="contestee" @click="etape = 3">{{ $t('factcheck.lancer.corriger') }}</FactcheckBouton>
            <FactcheckBouton :disabled="contestee" @click="contester">{{ $t(contestee ? 'factcheck.lancer.relecture_envoyee' : 'factcheck.lancer.relecture') }}</FactcheckBouton>
          </template>
          <template v-else>
            <FactcheckPartager v-if="controle.couleur === 'vert'" :libelle="$t('factcheck.lancer.inviter')" :texte="$t('factcheck.lancer.message', { phrase: f.phrase.trim() })" :url="`${site}${URL_FACTCHECK}?sujet=${controle.id}`" />
            <FactcheckBouton ton="plein" @click="emit('voir', controle.id)">{{ $t('factcheck.lancer.voir') }}</FactcheckBouton>
          </template>
        </div>
      </div>

      <p v-if="erreur" class="font-semibold text-af-faux" role="alert">{{ erreur }}</p>
      <div v-if="etape < 5" class="flex gap-2.5">
        <FactcheckBouton v-if="etape > 1" @click="etape--">{{ $t('factcheck.commun.retour') }}</FactcheckBouton>
        <FactcheckBouton ton="plein" submit class="flex-1" :disabled="!pret || envoi">{{ $t(envoi ? 'factcheck.lancer.en_cours' : etape === 4 ? 'factcheck.nav.lancer' : 'factcheck.commun.continuer') }}</FactcheckBouton>
      </div>
    </form>
  </AfricansModale>
</template>
