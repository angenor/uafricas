<script setup lang="ts">
/** « Est-ce encore vrai ? » : le résultat, et un avis par membre et par an. Il se lit à côté du travail, jamais à sa place. */
import type { AvisLibrafrica } from '~/composables/useJeuxLibrafrica'

const { t } = useI18n()
const route = useRoute()
const { chargerFiche, chargerTitres, nomType, nomLieu, ce, lien } = useLibrafrica()
const { lireVie } = useVieLibrafrica()
const { donnerAvis } = useJeuxLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const { initAuth, redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const { data: tous } = useAsyncData('librafrica-tous', () => chargerTitres({}))
/** Les titres qui ont un résultat à relire. */
const suite = computed(() => (tous.value?.titres ?? []).filter(c => c.minute))
const demande = computed(() => { const r = route.query.cote ?? route.query.titre; return typeof r === 'string' ? r : '' })
const reference = computed(() => demande.value || suite.value[0]?.ref || '')
const { data: fiche, status } = useAsyncData('librafrica-vrai', async () => (reference.value ? await chargerFiche(reference.value).catch(() => null) : null), { watch: [reference] })
const avis = ref<AvisLibrafrica | ''>('')
const donne = ref(false)
const texte = ref('')
const precise = ref(false)
const erreur = ref('')
const enCours = ref(false)
onMounted(initAuth)
watch(() => [fiche.value?.id, userStore.isAuthenticated], async () => {
  if (!import.meta.client) return
  avis.value = ''; donne.value = precise.value = false; texte.value = erreur.value = ''
  const id = fiche.value?.id
  if (!id || !userStore.isAuthenticated) return
  const v = await lireVie(id).catch(() => null)
  if (v?.avis.mien && fiche.value?.id === id && !donne.value) { avis.value = v.avis.mien; donne.value = true; texte.value = v.avis.textes.find(x => x.mien)?.texte ?? '' }
}, { immediate: true })
async function dire(x: AvisLibrafrica, avecTexte = false) {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  erreur.value = ''
  enCours.value = true
  try { await donnerAvis(fiche.value!.id, x, avecTexte ? texte.value : undefined); avis.value = x; donne.value = true; precise.value = avecTexte }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const autre = computed(() => {
  const l = suite.value, i = l.findIndex(c => c.ref === fiche.value?.ref)
  const c = l[(i + 1) % (l.length || 1)]
  return c && c.ref !== fiche.value?.ref ? { path: route.path, query: { vue: 'vrai', [c.cote ? 'cote' : 'titre']: c.ref } } : null
})
useHead({ title: () => `${t('librafrica.activites.nom.vrai')} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.activites.texte.vrai') })
const REPONSES: AvisLibrafrica[] = ['oui', 'non', 'nsp']
</script>

<template>
  <LibrafricaEnTete cle="vrai" etapes :titre="t('librafrica.activites.nom.vrai')" :texte="fiche ? t('librafrica.vrai.texte', { quoi: [fiche.annee ? t('librafrica.vrai.de', { type: nomType(fiche), annee: fiche.annee }) : nomType(fiche), nomLieu(fiche)].filter(Boolean).join(', ') }) : t('librafrica.activites.texte.vrai')">
    <div v-if="fiche?.trouve" class="grid items-start gap-[22px] md:grid-cols-[220px_minmax(0,1fr)] md:gap-[46px]">
      <NuxtLink :to="lien(fiche)" class="block max-w-[150px] md:max-w-none" :aria-label="fiche.titre_court ?? fiche.titre"><LibrafricaCouverture :titre="fiche" /></NuxtLink>
      <div class="min-w-0">
        <p class="mb-[22px] rounded-lg bg-af-sable px-5 py-[18px] font-(family-name:--font-af-titre) text-[21px] leading-[1.35] md:px-7 md:py-6 md:text-[25px]">{{ fiche.trouve }}</p>
        <template v-if="donne">
          <p class="text-[20px]" aria-live="polite"><b>{{ t('librafrica.vrai.merci') }}</b> {{ t(`librafrica.vrai.suite.${avis}`) }}</p>
          <form v-if="avis === 'non' && !precise" class="mt-4 max-w-[620px]" @submit.prevent="dire('non', true)">
            <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.vrai.change') }}<textarea v-model="texte" rows="3" maxlength="300" required :class="CHAMP_LIBRAFRICA" /></label>
            <p class="mt-2 text-af-atone">{{ t('librafrica.vie.public') }}</p>
            <button class="mt-4" :class="BOUTON_LIBRAFRICA" :disabled="enCours">{{ t('commun.actions.envoyer') }}</button>
          </form>
          <div class="mt-6 flex flex-wrap gap-3"><NuxtLink v-if="autre" :to="autre" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.vrai.autre') }}</NuxtLink><NuxtLink :to="lien(fiche)" :class="BOUTON_LIBRAFRICA">{{ t('librafrica.activites.voir_ce', { ce: ce(fiche) }) }}</NuxtLink><button type="button" class="inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4" @click="donne = false">{{ t('librafrica.vrai.changer') }}</button></div>
        </template>
        <div v-else class="flex flex-wrap gap-3"><button v-for="x in REPONSES" :key="x" type="button" class="min-h-[58px] rounded border border-af-atone-2 bg-af-surface px-6 text-[18px] font-semibold hover:border-af-chocolat hover:text-af-chocolat" :disabled="enCours" @click="dire(x)">{{ t(`librafrica.vrai.avis.${x}`) }}</button></div>
        <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>
      </div>
    </div>
    <div v-else-if="(reference && status !== 'success') || !tous" class="h-[290px] rounded-lg bg-af-bordure" aria-hidden="true" />
    <LibrafricaRienEncore v-else />
  </LibrafricaEnTete>
</template>
