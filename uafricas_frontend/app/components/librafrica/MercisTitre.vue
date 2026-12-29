<script setup lang="ts">
/** Remercier l'auteur d'un titre ; à l'auteur, ce qu'il a reçu. */
import type { FicheLibrafrica } from '~/composables/useLibrafrica'

const props = defineProps<{ fiche: FicheLibrafrica, auteur?: boolean }>()
const { t } = useI18n()
const { lireMercis } = useReponsesLibrafrica()
const userStore = useUserStore()
const mercis = shallowRef<Awaited<ReturnType<typeof lireMercis>> | null>(null)
const charger = async () => { if (userStore.isAuthenticated) mercis.value = await lireMercis(props.fiche.id).catch(() => null) }
onMounted(charger)
watch(() => userStore.isAuthenticated, charger)
/** « Remercier El Hadj Touré » : le premier nom quand ils sont plusieurs. */
const titre = computed(() => { const nom = props.fiche.auteurs?.replace(/ (et|,) .*|,.*/, ''); return nom ? t('librafrica.mercis.remercier', { auteur: nom }) : t('librafrica.mercis.dire') })
</script>

<template>
  <section v-if="auteur || mercis?.recus" class="rounded-lg bg-af-sable px-4 py-5 md:px-[26px] md:py-6">
    <h2 class="mb-3.5 text-[25px]">{{ t('librafrica.mercis.recus') }}</h2>
    <LibrafricaMercisRecus v-if="mercis?.recus?.length" :mercis="mercis.recus" />
    <p v-else>{{ t('librafrica.mercis.ils_arrivent') }}</p>
    <p class="mt-3 text-af-atone">{{ t('librafrica.mercis.a_vous_seul') }}</p>
  </section>
  <LibrafricaMercis v-else :livre="fiche.id" :miens="mercis?.miens ?? []" :titre="titre" :absent="!fiche.accord_le" />
</template>
