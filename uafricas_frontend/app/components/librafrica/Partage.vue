<script setup lang="ts">
/** « La lecture partagée » : former un groupe, prendre une part pour 14 jours, écrire trois lignes. L'adresse porte le groupe. */
import type { FicheLibrafrica } from '~/composables/useLibrafrica'
import type { PartLibrafrica } from '~/composables/useLectureLibrafrica'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const { formaterDate, formaterNombre } = useFormatLocale()
const { ce, lien } = useLibrafrica()
const { former, lireLecture, prendrePart, rendrePart, ecrirePart, arreterLecture } = useLectureLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const { quand } = useRencontreLibrafrica()
const PAGE = '/bibliotheque/numerique'

const groupe = computed(() => (typeof route.query.lecture === 'string' ? route.query.lecture : ''))
const { data: lecture, status, refresh } = useAsyncData('librafrica-lecture', async () => (groupe.value ? await lireLecture(groupe.value).catch(() => null) : null), { watch: [groupe] })
// Rendue par le serveur sans compte : on relit pour voir ma part et le groupe.
useRelireConnecte(async () => { if (groupe.value) await refresh() })

const fiche = shallowRef<FicheLibrafrica | null>(null)
const pages = ref<number | ''>('')
const lecteurs = ref(10)
const nombre = computed(() => (typeof pages.value === 'number' && pages.value >= 4 ? Math.min(3000, Math.floor(pages.value)) : 0))
/** Les parts telles que le serveur les fera. */
const apercu = computed(() => Array.from({ length: nombre.value >= lecteurs.value ? lecteurs.value : 0 }, (_, i) => Math.floor(i * nombre.value / lecteurs.value) + 1))
const total = computed(() => lecture.value?.pages ?? nombre.value)
const n = computed(() => lecture.value?.parts.length ?? lecteurs.value)
const chacun = computed(() => Math.ceil(total.value / n.value))
const minutes = computed(() => Math.max(10, Math.round(chacun.value * 2 / 5) * 5))
const prises = computed(() => lecture.value?.parts.filter(p => p.prise).length ?? 0)
const ma = computed(() => lecture.value?.parts.find(p => p.mienne && !p.faite))
const lues = computed(() => lecture.value?.parts.filter(p => p.lignes) ?? [])
const lignes = ref(['', '', ''])
watch(() => ma.value?.n, () => { lignes.value = ['', '', ''] })

const erreur = ref('')
const enCours = ref(false)
async function faire(action: () => Promise<unknown>) {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  erreur.value = ''
  enCours.value = true
  try { await action(); await refresh() }
  catch (e) { erreur.value = messageErreur(e); if (groupe.value) await refresh() }
  finally { enCours.value = false }
}
const creer = () => {
  if (nombre.value < lecteurs.value) { erreur.value = t('librafrica.partage.manque_pages'); return }
  return faire(async () => { const r = await former({ livre: fiche.value!.id, pages: nombre.value, parts: lecteurs.value }); await router.push({ path: PAGE, query: { vue: 'partage', lecture: r.id } }) })
}
const toucher = (p: PartLibrafrica) => { if (!p.prise) return faire(() => prendrePart(groupe.value, p.n)) }
const arreter = () => faire(async () => { await arreterLecture(groupe.value); await router.push({ path: PAGE, query: { vue: 'partage' } }) })
const inviter = ref(false)
const adresse = ref('')
watch(inviter, (o) => { if (o) adresse.value = window.location.href })
useHead({ title: () => `${t('librafrica.activites.nom.partage')} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.activites.texte.partage') })
const CASE = 'grid min-h-16 place-items-center rounded border px-1 text-[17px] font-semibold tabular-nums'
const LIEN = 'inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4'
</script>

<template>
  <LibrafricaEnTete cle="partage" etapes :titre="t('librafrica.activites.nom.partage')" :texte="total ? t('librafrica.partage.texte', { pages: formaterNombre(total), n }) : t('librafrica.activites.texte.partage')">
    <div v-if="lecture" class="grid items-start gap-[22px] md:grid-cols-[220px_minmax(0,1fr)] md:gap-[46px]">
      <div v-if="lecture.titre"><NuxtLink :to="lien(lecture.titre)" class="block max-w-[150px] md:max-w-none" :aria-label="lecture.titre.titre_court ?? lecture.titre.titre"><LibrafricaCouverture :titre="lecture.titre" /></NuxtLink><NuxtLink :to="lien(lecture.titre)" class="mt-1" :class="LIEN">{{ t('librafrica.activites.lire_ce', { ce: ce(lecture.titre) }) }}</NuxtLink></div>
      <div class="min-w-0">
        <i18n-t keypath="librafrica.partage.compte" tag="p" class="text-[21px] md:text-[23px]" scope="global"><template #n><b class="text-af-chocolat">{{ n }}</b></template><template #pages><b class="text-af-chocolat">{{ chacun }}</b></template><template #minutes><b class="text-af-chocolat">{{ minutes }}</b></template></i18n-t>
        <div class="my-[18px] grid grid-cols-[repeat(auto-fill,minmax(64px,1fr))] gap-2" role="group" :aria-label="t('librafrica.partage.choisir')">
          <button v-for="p in lecture.parts" :key="p.n" type="button" :class="[CASE, p.mienne ? 'border-af-chocolat bg-af-chocolat text-af-surface' : p.prise ? 'border-af-vert bg-af-vert text-af-surface' : 'border-af-atone-2 bg-af-surface hover:border-af-chocolat']" :disabled="enCours || p.prise" :aria-label="t(p.mienne ? 'librafrica.partage.part_mienne' : p.prise ? 'librafrica.partage.part_prise' : 'librafrica.partage.part', { de: p.de, a: p.a })" @click="toucher(p)">{{ p.de }}<LibrafricaIcone v-if="p.faite" nom="coche" class="size-5" /></button>
        </div>
        <p class="text-[19px] text-af-atone" aria-live="polite">{{ lecture.finie ? t('librafrica.partage.finie') : !prises ? t('librafrica.partage.touchez') : prises < n ? t('librafrica.partage.prises', prises) : t('librafrica.partage.tout_pris') }}</p>

        <form v-if="ma" class="mt-6 rounded-lg bg-af-surface px-4 py-5 md:px-6" @submit.prevent="faire(() => ecrirePart(groupe, ma!.n, lignes))">
          <h2 class="font-(family-name:--font-af-titre) text-[24px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.partage.votre_part', { de: ma.de, a: ma.a }) }}</h2>
          <p v-if="ma.jusqu_au" class="mt-1 text-af-atone">{{ t('librafrica.partage.jusqu', { date: formaterDate(ma.jusqu_au) }) }}</p>
          <fieldset class="mt-4"><legend :class="INTITULE_LIBRAFRICA">{{ t('librafrica.partage.trois_lignes') }}</legend>
            <input v-for="i in 3" :key="i" v-model="lignes[i - 1]" required maxlength="200" :class="CHAMP_LIBRAFRICA" :aria-label="t('librafrica.partage.ligne', { n: i })"></fieldset>
          <div class="mt-4 flex flex-wrap items-center gap-x-5 gap-y-3"><button :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('librafrica.partage.donner_lignes') }}</button><button type="button" :class="LIEN" :disabled="enCours" @click="faire(() => rendrePart(groupe, ma!.n))">{{ t('librafrica.partage.rendre') }}</button></div>
        </form>
        <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>

        <p v-if="lecture.rencontre" class="mt-6 text-[18px]"><ClientOnly>{{ t('librafrica.partage.rencontre', { quand: quand(lecture.rencontre.debut) }) }}</ClientOnly> <NuxtLink :to="`/evenements/${lecture.rencontre.evenement}`" :class="LIEN">{{ t('librafrica.seconde.voir') }}</NuxtLink></p>
        <p v-else-if="lecture.organise && lecture.titre" class="mt-6 text-[18px]">{{ t('librafrica.partage.jour_venu') }} <NuxtLink :to="{ path: PAGE, query: { vue: 'seconde', [lecture.titre.cote ? 'cote' : 'titre']: lecture.titre.ref, lecture: groupe } }" :class="LIEN">{{ t('librafrica.partage.se_retrouver') }}</NuxtLink></p>
        <section v-if="lues.length" class="mt-8">
          <h2 class="mb-2 font-(family-name:--font-af-titre) text-[26px] leading-tight text-af-chocolat-fonce">{{ t(lecture.finie ? 'librafrica.partage.synthese' : 'librafrica.partage.deja_lu') }}</h2>
          <ol class="wrap-anywhere"><li v-for="p in lues" :key="p.n" class="border-af-bordure py-4 not-first:border-t"><b class="font-semibold">{{ t('librafrica.partage.pages', { de: p.de, a: p.a }) }}</b><span class="text-af-atone"> · {{ p.qui }}</span><p v-for="(l, i) in p.lignes" :key="i" class="mt-1 text-[18px]">{{ l }}</p></li></ol>
        </section>
        <div class="mt-6 flex flex-wrap items-center gap-x-5 gap-y-3"><button v-if="!lecture.finie" type="button" :class="BOUTON_PLEIN_LIBRAFRICA" @click="inviter = true">{{ t('librafrica.partage.inviter') }}</button><button v-if="lecture.organise && !lecture.finie" type="button" :class="LIEN" :disabled="enCours" @click="arreter">{{ t('librafrica.partage.arreter') }}</button></div>
      </div>
    </div>
    <div v-else-if="groupe && status !== 'success'" class="h-[290px] rounded-lg bg-af-bordure" aria-hidden="true" />
    <template v-else>
      <p v-if="groupe" class="mb-6 text-[19px]">{{ t('librafrica.partage.absente') }}</p>
      <LibrafricaChoisirTitre vue="partage" @fiche="fiche = $event">
        <form novalidate @submit.prevent="creer">
          <label class="max-w-[300px]" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.partage.combien_pages') }}<input v-model="pages" type="number" min="4" max="3000" inputmode="numeric" :class="CHAMP_LIBRAFRICA"></label>
          <label class="mt-5" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.partage.combien') }}<input v-model.number="lecteurs" type="range" min="4" max="20" class="mt-3 block h-11 w-full accent-af-chocolat"></label>
          <i18n-t v-if="nombre" keypath="librafrica.partage.compte" tag="p" class="mt-2 text-[21px] md:text-[23px]" scope="global"><template #n><b class="text-af-chocolat">{{ lecteurs }}</b></template><template #pages><b class="text-af-chocolat">{{ chacun }}</b></template><template #minutes><b class="text-af-chocolat">{{ minutes }}</b></template></i18n-t>
          <p v-else class="mt-2 text-[21px] md:text-[23px]"><b class="text-af-chocolat">{{ lecteurs }}</b> {{ t('librafrica.partage.lecteurs') }}</p>
          <div v-if="apercu.length" class="my-[18px] grid grid-cols-[repeat(auto-fill,minmax(64px,1fr))] gap-2" aria-hidden="true"><span v-for="p in apercu" :key="p" :class="CASE" class="border-af-atone-2 bg-af-surface">{{ p }}</span></div>
          <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>
          <button class="mt-4" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('librafrica.activites.geste.partage') }}</button>
        </form>
      </LibrafricaChoisirTitre>
    </template>
    <AfricansModalePartage v-if="lecture" :is-open="inviter" :titre="t('librafrica.partage.inviter')" :url="adresse" :texte-partage="t('librafrica.partage.invitation')" sans-mur @close="inviter = false" />
  </LibrafricaEnTete>
</template>
