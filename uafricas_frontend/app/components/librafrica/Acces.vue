<script setup lang="ts">
/**
 * Ce qu'on peut lire, garder, demander. Le serveur ne donne l'adresse d'un fichier
 * que s'il est ouvert ; un lecteur connecté demande la sienne (membres, personnes
 * choisies, accès accordé, auteur).
 */
import type { FicheLibrafrica } from '~/composables/useLibrafrica'
import type { AccesLecteur } from '~/composables/useDepotLibrafrica'

const props = defineProps<{ fiche: FicheLibrafrica }>()
const emit = defineEmits<{ auteur: [numero: string], ferme: [] }>()
const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { fichier, lien: versFiche } = useLibrafrica()
const { lireAcces, messageErreur } = useDepotLibrafrica()
const { demander } = useAccesLibrafrica()
const { initAuth, redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const lecture = ref(false)
const droits = ref(false)
const erreur = ref('')
const mien = shallowRef<AccesLecteur | null>(null)

async function charger() {
  if (!props.fiche.signe || !userStore.isAuthenticated) return
  mien.value = await lireAcces(props.fiche.id).catch(() => null)
  if (mien.value?.depot) emit('auteur', mien.value.depot)
}
onMounted(async () => { await initAuth(); await charger() })

const texte = computed(() => mien.value?.texte ?? props.fiche.document)
const lien = computed(() => mien.value?.lien ?? props.fiche.lien)
const garder = computed(() => mien.value?.telechargeable ?? props.fiche.telechargeable)
/** Un texte signé se garde par `garder=1` ; un document d'avant, par son adresse. */
const copie = computed(() => texte.value && fichier(props.fiche.signe ? `${texte.value}${texte.value.includes('?') ? '&' : '?'}garder=1` : texte.value))
const dansLaPage = computed(() => !['word', 'epub'].includes(props.fiche.forme))
const ferme = computed(() => (['attente', 'membres', 'date', 'personnes', 'demande', 'fiche', 'signale'] as string[]).includes(props.fiche.acces))
const gardien = computed(() => props.fiche.depot?.split(',')[0] ?? '')
const suite = computed(() => mien.value?.personnel?.demandes.lire)

async function demanderAcces() {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  erreur.value = ''
  try { await demander(props.fiche.id, 'lire'); await charger() }
  catch (e) { erreur.value = messageErreur(e) }
}
const signaler = () => (userStore.isAuthenticated ? (droits.value = true) : redirigerVersConnexion())
const PRINCIPAL = 'mb-2.5 flex min-h-[52px] w-full items-center justify-center gap-2.5 rounded bg-af-chocolat px-4 text-[18px] font-semibold text-af-surface hover:bg-af-chocolat-fonce disabled:bg-af-atone'
const SECOND = 'mb-2.5 flex min-h-[52px] w-full items-center justify-center gap-2.5 rounded border border-af-atone-2 px-4 text-[18px] font-semibold hover:border-af-chocolat'
</script>

<template>
  <aside class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
    <h2 class="flex items-center gap-2.5 bg-af-chocolat-fonce px-6 py-[18px] text-[24px] !text-af-surface"><LibrafricaIcone v-if="ferme" nom="cadenas" />{{ t(`librafrica.acces.titre.${fiche.acces}`, { date: formaterDate(fiche.ouvert_le) }) }}</h2>
    <div class="px-6 py-5">
      <template v-if="texte">
        <NuxtLink v-if="dansLaPage && fiche.signe" :to="versFiche(fiche, 'lire')" :class="PRINCIPAL"><LibrafricaIcone :nom="fiche.forme === 'son' ? 'forme-son' : 'lire'" />{{ t(fiche.forme === 'son' ? 'commun.actions.ecouter' : 'librafrica.acces.lire') }}</NuxtLink>
        <button v-else-if="dansLaPage" type="button" :class="PRINCIPAL" @click="lecture = true"><LibrafricaIcone nom="lire" />{{ t('librafrica.acces.lire') }}</button>
        <a v-if="garder && copie" :href="copie" download :class="SECOND"><LibrafricaIcone nom="telecharger" />{{ t('commun.actions.telecharger') }}</a>
        <p v-else-if="mien?.personnel?.copie || (!mien && fiche.telechargement === 'protegee')" class="text-af-atone">{{ t('librafrica.acces.copie_possible') }}</p>
        <p v-else-if="fiche.telechargement === 'demande'" class="text-af-atone">{{ t('librafrica.acces.copie_demande') }}</p>
        <p v-else class="text-af-atone">{{ t('librafrica.acces.lecture_seule') }}</p>
        <p v-if="mien?.personnel?.jusqu_au" class="mt-2 font-semibold text-af-vert">{{ t('librafrica.acces.ouvert_pour_vous', { date: formaterDate(mien.personnel.jusqu_au) }) }}</p>
      </template>
      <template v-else-if="lien">
        <a :href="lien" target="_blank" rel="noopener noreferrer" :class="PRINCIPAL"><LibrafricaIcone nom="lire" />{{ t(fiche.acces === 'extrait' ? 'librafrica.acces.lire_extrait' : 'librafrica.acces.lire') }}</a>
        <p v-if="fiche.acces === 'extrait'" class="text-af-atone">{{ t('librafrica.acces.extrait_texte', { editeur: fiche.editeur }) }}</p>
        <p v-else-if="gardien" class="text-af-atone">{{ t('librafrica.acces.garde_par', { nom: gardien }) }}</p>
      </template>
      <template v-else-if="ferme">
        <button v-if="fiche.acces === 'membres' && !userStore.isAuthenticated" type="button" :class="PRINCIPAL" @click="redirigerVersConnexion()">{{ t('librafrica.acces.connexion') }}</button>
        <template v-if="fiche.acces === 'demande'">
          <button type="button" :class="PRINCIPAL" :disabled="suite === 'attente' || suite === 'non'" @click="demanderAcces">{{ t(suite === 'attente' ? 'librafrica.acces.envoyee' : 'librafrica.acces.demander') }}</button>
          <p class="text-af-atone" aria-live="polite">{{ t(suite === 'non' ? 'librafrica.lecture.refus' : suite === 'attente' ? 'librafrica.acces.repond' : 'librafrica.acces.ferme.demande') }}</p>
        </template>
        <p v-else class="text-af-atone">{{ t(`librafrica.acces.ferme.${fiche.acces}`) }}</p>
      </template>
      <p v-else-if="fiche.signe && fiche.depot" class="text-af-atone">{{ t('librafrica.acces.depot_ou', { lieu: fiche.depot }) }}</p>
      <p v-else-if="fiche.signe && !dansLaPage" class="text-af-atone">{{ t('librafrica.acces.sans_page') }}</p>
      <p v-else class="text-af-atone">{{ t(fiche.editeur ? 'librafrica.acces.papier_editeur' : 'librafrica.acces.papier', { editeur: fiche.editeur ?? '' }) }}</p>
      <p v-if="erreur" role="alert" class="mt-2 font-semibold text-af-faux">{{ erreur }}</p>

      <template v-if="mien?.depot">
        <p v-if="ferme && mien.ouvert" class="mt-2.5 text-af-atone">{{ t('librafrica.acces.a_vous') }}</p>
        <ul class="mt-4 border-t border-af-bordure pt-2">
          <li v-for="u in USAGES_LIBRAFRICA" :key="u" class="flex items-center gap-3 py-1.5 text-[17px] leading-tight"><LibrafricaIcone :nom="fiche.usages.includes(u) ? 'coche' : u === 'ia' ? 'fermer' : 'acces-demande'" class="size-5" :class="fiche.usages.includes(u) ? 'text-af-vert' : 'text-af-chocolat'" />{{ t(`librafrica.depot.usage.${u}`) }}<span class="ms-auto shrink-0 text-af-atone">{{ t(`librafrica.acces.droit.${fiche.usages.includes(u) ? 'oui' : u === 'ia' ? 'non' : 'demande'}`) }}</span></li>
        </ul>
        <div class="mt-1 flex flex-wrap gap-x-5">
          <NuxtLink :to="{ path: '/bibliotheque/numerique', query: { depot: mien.depot } }" class="inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4">{{ t('librafrica.acces.changer') }}</NuxtLink>
          <NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'contributions' } }" class="inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4">{{ t('librafrica.contributions.titre') }}</NuxtLink>
        </div>
      </template>
      <LibrafricaDemander v-else-if="fiche.signe && !['signale', 'attente'].includes(fiche.acces)" :fiche="fiche" :personnel="mien?.personnel" @fait="charger" />
      <div class="mt-3.5 border-t border-af-bordure pt-3.5">
        <p v-if="fiche.auteurs" class="font-semibold">© {{ [fiche.auteurs, fiche.annee].filter(Boolean).join(', ') }}</p>
        <button v-if="!mien?.depot && fiche.acces !== 'signale'" type="button" class="-mb-2 min-h-11 text-start text-af-atone underline underline-offset-4 hover:text-af-chocolat" @click="signaler">{{ t('librafrica.droits.signaler') }}</button>
      </div>
    </div>
    <CommonPdfViewer v-if="lecture && texte" :url="fichier(texte)" :acces="garder ? 'Téléchargeable' : 'Lecture'" @close="lecture = false" />
    <LibrafricaDroits v-model="droits" :fiche="fiche" @ferme="emit('ferme')" />
  </aside>
</template>
