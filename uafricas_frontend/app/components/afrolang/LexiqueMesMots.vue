<template>
  <div>
    <p v-if="erreur" role="alert" class="mb-4 text-[14px]/[1.4] text-af-faux">{{ erreur }}</p>

    <div v-if="chargement && !page" class="flex flex-col gap-3">
      <div v-for="n in 3" :key="n" class="h-16 animate-pulse rounded bg-af-bordure" />
    </div>

    <p v-else-if="page && !page.total" class="py-8 text-[16px]/[1.5] text-af-corps">
      {{ $t('afrolang.lexique.vide_moi') }}
    </p>

    <template v-else-if="page">
      <ul class="divide-y divide-af-bordure rounded-lg border border-af-bordure bg-af-surface px-5">
        <li v-for="m in page.data" :key="m.id" class="flex flex-wrap items-baseline gap-x-4 gap-y-1 py-4">
          <p class="min-w-0 flex-1 basis-60 text-[16px]/[1.4] text-af-corps">
            <bdi class="font-bold text-af-encre">{{ m.mot }}</bdi>
            <span class="text-af-atone"> · {{ m.langue }} · </span>
            <bdi>{{ m.signification }}</bdi>
          </p>
          <p class="text-[14px]/[1.4] font-semibold" :class="ETATS[m.etat].classe">
            <font-awesome-icon :icon="ETATS[m.etat].icone" class="me-1.5" />
            {{ $t(ETATS[m.etat].libelle) }}
          </p>
          <button
            v-if="m.etat === 'en_attente'"
            type="button"
            class="text-[14px]/[1.4] text-af-atone hover:text-af-encre hover:underline disabled:opacity-50"
            :disabled="retraitEnCours === m.id"
            :aria-label="`${$t('commun.actions.retirer')} : ${m.mot}`"
            @click="reprendre(m)"
          >
            {{ $t('commun.actions.retirer') }}
          </button>
          <p v-if="m.motif_refus" class="basis-full text-[14px]/[1.5] text-af-corps">
            {{ $t('afrolang.lexique.motif', { motif: m.motif_refus }) }}
          </p>
        </li>
      </ul>
      <AfrolangLexiquePagination class="mt-6" :page="page.page" :total="page.total_pages" @aller="charger" />
    </template>
  </div>
</template>

<script setup lang="ts">
import { messageErreurLexique, type MaPropositionLexique, type PageLexique } from '~/composables/useLexique'

/** Les mots du membre, avec leur état et, en cas de refus, le motif. */
const ETATS: Record<MaPropositionLexique['etat'], { libelle: string, icone: string, classe: string }> = {
  en_attente: { libelle: 'commun.etats.en_attente', icone: 'fa-solid fa-clock', classe: 'text-af-atone' },
  valide: { libelle: 'commun.etats.publie', icone: 'fa-solid fa-circle-check', classe: 'text-af-vert' },
  refuse: { libelle: 'commun.etats.rejete', icone: 'fa-solid fa-circle-xmark', classe: 'text-af-faux' },
}

const { t } = useI18n()
const { listerMesMots, retirer } = useLexique()

const page = ref<PageLexique<MaPropositionLexique> | null>(null)
const chargement = ref(true)
const erreur = ref<string | null>(null)
const retraitEnCours = ref<string | null>(null)

const charger = async (n = page.value?.page ?? 1) => {
  chargement.value = true
  try {
    page.value = await listerMesMots(n)
    erreur.value = null
  }
  catch (e: unknown) {
    erreur.value = messageErreurLexique(e) ?? t('commun.etats.erreur_chargement')
  }
  finally {
    chargement.value = false
  }
}

const reprendre = async (m: MaPropositionLexique) => {
  if (!confirm(t('afrolang.proposition_carte.confirmer_retrait'))) return
  retraitEnCours.value = m.id
  let refus: string | null = null
  try {
    await retirer(m.id)
  }
  catch (e: unknown) {
    refus = messageErreurLexique(e) ?? t('commun.etats.erreur_generique')
  }
  // Rechargé même après un refus : le mot a pu être examiné entre-temps.
  await charger()
  if (refus) erreur.value = refus
  retraitEnCours.value = null
}

onMounted(() => charger(1))
defineExpose({ recharger: () => charger(1) })
</script>
