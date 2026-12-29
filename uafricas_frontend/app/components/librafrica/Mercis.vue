<script setup lang="ts">
/** Remercier d'un geste : cinq visages, un de chaque, que l'on peut reprendre. */
const props = defineProps<{ livre?: string, reponse?: string, titre: string, miens: VisageLibrafrica[], /** Pas encore inscrit : il les trouvera en arrivant. */ absent?: boolean, serre?: boolean }>()
const { t } = useI18n()
const { remercier } = useReponsesLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const donnes = ref(new Set<VisageLibrafrica>())
watch(() => props.miens, (m) => { donnes.value = new Set(m) }, { immediate: true })
const enCours = ref(false)
const erreur = ref('')
async function donner(v: VisageLibrafrica) {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  if (enCours.value) return
  const oui = !donnes.value.has(v)
  const poser = (la: boolean) => { const s = new Set(donnes.value); if (la) s.add(v); else s.delete(v); donnes.value = s }
  erreur.value = ''
  enCours.value = true
  poser(oui)
  try { await remercier({ livre: props.livre, reponse: props.reponse }, v, oui) }
  catch (e) { poser(!oui); erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const note = computed(() => t(`librafrica.mercis.${!donnes.value.size ? 'un_geste' : props.absent ? 'en_arrivant' : 'envoye'}`))
</script>

<template>
  <section :class="serre ? 'mt-4' : 'rounded-lg bg-af-sable px-4 py-5 md:px-[26px] md:py-6'">
    <h2 class="font-(family-name:--font-af-titre) leading-tight wrap-anywhere text-af-chocolat-fonce" :class="serre ? 'mb-2 text-[20px]' : 'mb-3.5 text-[25px]'">{{ titre }}</h2>
    <div class="grid gap-2" :class="serre ? 'grid-cols-5' : 'grid-cols-3 sm:grid-cols-5 sm:gap-2.5'">
      <button v-for="v in VISAGES_LIBRAFRICA" :key="v" type="button" class="grid min-w-0 content-start justify-items-center gap-2 rounded-lg border-2 border-transparent bg-af-surface leading-tight font-semibold hover:border-af-bordure aria-pressed:border-af-chocolat aria-pressed:bg-af-or/45" :class="serre ? 'px-0.5 py-2 text-[13px]' : 'px-2 pt-3.5 pb-2.5 text-[16px]'" :aria-pressed="donnes.has(v)" @click="donner(v)">
        <LibrafricaVisage :nom="v" :class="serre ? 'size-[38px]' : 'size-[54px]'" />{{ t(`librafrica.mercis.${v}`) }}
      </button>
    </div>
    <p aria-live="polite" class="mt-3 text-af-atone">{{ note }}</p>
    <p v-if="erreur" role="alert" class="mt-1 font-semibold text-af-faux">{{ erreur }}</p>
  </section>
</template>
