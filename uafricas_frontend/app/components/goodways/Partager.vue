<script setup lang="ts">
import type { Pratique } from '~/utils/goodways'
import { construireReseaux, ouvrirPartage, usePartageExterne } from '~/composables/usePartageExterne'
/** Partage d'une fiche : son fil, les réseaux, le lien. */
const props = defineProps<{ p: Pratique }>()
const { t } = useI18n()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { partagerContribution } = useGouvernance()
const { tracerPartage } = usePartageExterne()
const { route } = useEcranGoodways()

const adresse = ref('')
const dit = ref('')
const surFil = ref(false)
const envoi = ref(false)
onMounted(() => { adresse.value = `${window.location.origin}${route.path}?pratique=${props.p.ref}` })
const reseaux = computed(() => construireReseaux(t('goodways.partage.texte', { titre: props.p.titre }), adresse.value))

async function mettreSurFil() {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  if (surFil.value) return
  envoi.value = true
  try {
    await partagerContribution('goodhabits', props.p.id)
    surFil.value = true
    dit.value = t('goodways.partage.fil_dit')
  }
  catch { dit.value = t('goodways.commun.erreur') }
  finally { envoi.value = false }
}
async function copier() {
  try { await navigator.clipboard.writeText(adresse.value); dit.value = t('goodways.commun.lien_copie') }
  catch { dit.value = adresse.value }
}
const partager = (r: (typeof reseaux.value)[number]) => {
  ouvrirPartage(r)
  if (r.reseau) tracerPartage('bad_habit', props.p.id, r.reseau)
}
const ROND = 'grid size-[42px] place-items-center rounded-full bg-af-sable text-af-chocolat hover:bg-af-sable-fonce md:size-11'
</script>

<template>
  <div class="mt-1 border-t border-af-bordure pt-3.5">
    <h2 class="mb-2 text-lg">{{ t('goodways.partage.titre') }}</h2>
    <div class="flex flex-wrap items-center justify-between gap-2 md:justify-start">
      <button type="button" :aria-pressed="surFil" :disabled="envoi" class="flex min-h-11 w-full items-center justify-center gap-2 rounded-lg border-2 border-af-chocolat px-4 text-base font-bold text-af-chocolat" :class="surFil ? 'bg-af-sable-fonce' : 'bg-af-surface hover:bg-af-sable'" @click="mettreSurFil">
        <GoodwaysIcone :d="surFil ? ICONES.coche : ICONES.fil" :taille="22" />{{ surFil ? t('goodways.partage.fil_fait') : t('goodways.partage.fil') }}
      </button>
      <button v-for="r in reseaux" :key="r.nom" type="button" :class="ROND" :aria-label="t('goodways.partage.sur', { reseau: r.nom })" :title="r.nom" @click="partager(r)"><font-awesome-icon :icon="r.icon" class="text-lg" /></button>
      <button type="button" :class="ROND" :aria-label="t('goodways.commun.copier_lien')" :title="t('goodways.commun.copier_lien')" @click="copier"><GoodwaysIcone :d="ICONES.lien" :taille="22" /></button>
    </div>
    <p v-if="dit" aria-live="polite" class="mt-2 text-sm wrap-anywhere text-af-atone">{{ dit }}</p>
  </div>
</template>
