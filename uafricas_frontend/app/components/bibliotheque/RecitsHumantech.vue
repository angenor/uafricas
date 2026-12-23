<script setup lang="ts">
/**
 * Récits des bibliothèques vivantes gardés dans Librafrica : enregistrés sur
 * Humantech, écoutés et validés par la modération (migration 96,
 * `GET /api/humantech/recits`). Rien ne s'affiche tant qu'aucun récit n'est validé.
 */
interface Recit {
  id: string
  titre: string
  sujet: string | null
  langue: string | null
  type: 'audio' | 'video'
  duree: number
  date: string | null
  auteur: string
  bibliotheque: string | null
  adresse: string
}

const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const apiBase = useRuntimeConfig().public.apiBaseUrl as string

const recits = ref<Recit[]>([])
const page = ref(1)
const pages = ref(1)
const chargement = ref(false)

async function charger(suite = false) {
  chargement.value = true
  try {
    const r = await $fetch<{ data: { recits: Recit[], total_pages: number } }>(`${apiBase}/api/humantech/recits`, {
      params: { page: page.value, par_page: 6 },
    })
    recits.value = suite ? [...recits.value, ...r.data.recits] : r.data.recits
    pages.value = r.data.total_pages
  }
  catch {
    // Les récits sont un plus : la bibliothèque reste lisible sans eux.
  }
  finally {
    chargement.value = false
  }
}
onMounted(() => charger())

function voirPlus() {
  page.value += 1
  charger(true)
}

const duree = (s: number) => {
  const h = Math.floor(s / 3600)
  const m = Math.floor(s / 60) % 60
  return h ? `${h} h ${String(m).padStart(2, '0')}` : `${Math.max(1, m)} min`
}
</script>

<template>
  <section v-if="recits.length" class="flex flex-col gap-4" aria-labelledby="titre-recits">
    <div>
      <h2 id="titre-recits" class="text-[22px]/[1.2] text-af-encre">{{ t('bibliotheque.numerique.recits.titre') }}</h2>
      <p class="mt-1 text-[14px]/[1.5] text-af-corps">
        {{ t('bibliotheque.numerique.recits.texte') }}
        <NuxtLink to="/bibliotheque/humaine" class="text-af-chocolat hover:underline">{{ t('bibliotheque.numerique.recits.lien') }}</NuxtLink>
      </p>
    </div>
    <ul class="grid gap-4 sm:grid-cols-2">
      <li v-for="r in recits" :key="r.id" class="flex flex-col gap-2 rounded-lg border border-af-bordure bg-af-surface p-4">
        <p class="text-[16px]/[1.3] font-semibold text-af-encre">{{ r.titre }}</p>
        <p class="text-[13px]/[1.4] text-af-atone">
          <NuxtLink v-if="r.bibliotheque" :to="`/bibliotheque/humaine/personne/${r.bibliotheque}`" class="text-af-chocolat hover:underline">{{ r.auteur }}</NuxtLink>
          <template v-else>{{ r.auteur }}</template>
          · {{ r.type === 'video' ? t('bibliotheque.numerique.recits.video') : t('bibliotheque.numerique.recits.voix') }}
          · <span class="tabular-nums">{{ duree(r.duree) }}</span>
          <template v-if="r.langue"> · {{ r.langue }}</template>
          <template v-if="r.date"> · {{ formaterDate(r.date) }}</template>
        </p>
        <p v-if="r.sujet" class="text-[13px]/[1.4] text-af-corps">{{ r.sujet }}</p>
        <video v-if="r.type === 'video'" :src="apiBase + r.adresse" controls preload="none" class="mt-auto w-full rounded bg-black" />
        <audio v-else :src="apiBase + r.adresse" controls preload="none" class="mt-auto w-full" />
      </li>
    </ul>
    <button
      v-if="page < pages"
      type="button"
      class="self-start rounded border border-af-encre px-4 py-2 text-[14px]/[1.4] text-af-encre"
      :disabled="chargement"
      @click="voirPlus"
    >
      {{ t('bibliotheque.numerique.recits.plus') }}
    </button>
  </section>
</template>
