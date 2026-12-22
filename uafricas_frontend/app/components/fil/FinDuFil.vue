<template>
  <!-- Fin du fil et fil vide (inventaire § 3.9, « États de fin »). -->
  <section class="rounded-lg border border-af-bordure bg-af-surface px-6 py-8 text-center">
    <img src="/logos/logo-africans.png" alt="AfricanS" class="mx-auto mb-4 h-14 w-auto" width="140" height="56" loading="lazy">
    <template v-if="vide">
      <h2 class="text-[20px]/[1.3] text-af-encre">{{ filtre ? t('accueil.fin.vide_choix') : t('accueil.fin.vide_titre') }}</h2>
      <p class="mt-2 text-[15px]/[1.5] text-af-corps">{{ filtre ? t('accueil.fin.vide_choix_texte') : t('accueil.fin.vide_texte') }}</p>
      <div class="mt-5 flex flex-wrap justify-center gap-3">
        <button
          v-if="filtre"
          type="button"
          class="rounded border border-af-encre px-4 py-2 text-[15px] font-semibold text-af-encre transition-colors duration-200 ease-out hover:bg-af-fond"
          @click="emit('revoir')"
        >
          {{ t('accueil.fin.tout_revoir') }}
        </button>
        <button
          type="button"
          class="rounded bg-af-chocolat px-4 py-2 text-[15px] font-semibold text-af-surface transition-colors duration-200 ease-out hover:bg-af-encre"
          @click="emit('publier')"
        >
          {{ t('accueil.fin.publier') }}
        </button>
      </div>
    </template>

    <template v-else>
      <h2 class="text-[20px]/[1.3] text-af-encre">{{ filtre ? t('accueil.fin.tout_vu_choix') : t('accueil.fin.tout_vu') }}</h2>
      <p class="mt-2 text-[15px]/[1.5] text-af-corps">{{ t('accueil.fin.revenez') }}</p>
      <div class="mt-5 flex flex-wrap justify-center gap-3">
        <button
          v-if="filtre"
          type="button"
          class="rounded border border-af-encre px-4 py-2 text-[15px] font-semibold text-af-encre transition-colors duration-200 ease-out hover:bg-af-fond"
          @click="emit('revoir')"
        >
          {{ t('accueil.fin.tout_revoir') }}
        </button>
        <button
          type="button"
          class="inline-flex items-center gap-2 rounded border border-af-encre px-4 py-2 text-[15px] font-semibold text-af-encre transition-colors duration-200 ease-out hover:bg-af-fond"
          @click="partager"
        >
          <font-awesome-icon icon="fa-solid fa-share-nodes" class="size-3.5" aria-hidden="true" />
          {{ t('accueil.fin.partager') }}
        </button>
      </div>
      <p v-if="copie" class="mt-3 text-[14px] text-af-vert" role="status">{{ t('accueil.fin.lien_copie') }}</p>
      <p class="mt-6 text-[14px]/[1.5] text-af-atone">
        {{ t('accueil.fin.partenaire') }}
        <NuxtLink to="/a-propos/partenaires" class="font-semibold text-af-chocolat underline underline-offset-[3px]">{{ t('accueil.fin.partenaire_lien') }}</NuxtLink>
      </p>
    </template>
  </section>
</template>

<script setup lang="ts">
defineProps<{
  /** Aucune carte. */
  vide?: boolean
  /** Une envie, une application ou des mots sont choisis. */
  filtre?: boolean
}>()
const emit = defineEmits<{ revoir: [], publier: [] }>()
const { t } = useI18n()
const copie = ref(false)

/** La feuille de partage du téléphone, sinon le lien copié. */
async function partager() {
  const url = window.location.origin
  if (navigator.share) {
    try { await navigator.share({ title: 'AfricanS', url }) }
    catch { /* partage annulé */ }
    return
  }
  await navigator.clipboard?.writeText(url)
  copie.value = true
  setTimeout(() => { copie.value = false }, 2500)
}
</script>
