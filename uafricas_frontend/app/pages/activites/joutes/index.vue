<script setup lang="ts">
/**
 * Les joutes de la Bataille des alliances (feature 017, US7) : en cours, puis
 * closes depuis moins de 30 jours.
 */
import type { JouteListeeAPI } from '~/composables/useAlliances'
import { messageErreurAlliance } from '~/composables/useAlliances'

definePageMeta({ layout: false })
useHead({ title: 'Bataille des alliances | Activités | AfricanS' })

const { lister } = useAlliances()
const joutes = ref<JouteListeeAPI[]>([])
const chargement = ref(true)
const erreur = ref('')

onMounted(async () => {
  try {
    joutes.value = await lister()
  }
  catch (e) {
    erreur.value = messageErreurAlliance(e)
  }
  finally {
    chargement.value = false
  }
})

const enCours = computed(() => joutes.value.filter(j => !j.close_at))
const closes = computed(() => joutes.value.filter(j => j.close_at))
const date = (iso: string) => new Date(iso).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' })
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Bataille des alliances' }]" />
    </template>

    <div class="flex flex-col gap-8 pb-24">
      <header>
        <h1 class="text-[24px]/[1.3] font-bold text-af-encre">Bataille des alliances</h1>
        <p class="mt-1 max-w-2xl text-[15px]/[1.6] text-af-corps">
          Des joutes amicales entre peuples liés par une alliance à plaisanterie. Trois manches, trois défis :
          choisissez votre camp, publiez votre meilleure réplique, et la communauté désigne la plus belle.
        </p>
      </header>

      <p v-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>
      <div v-if="chargement" class="grid gap-4 sm:grid-cols-2">
        <div v-for="i in 2" :key="i" class="h-40 animate-pulse rounded-[10px] bg-af-bordure" />
      </div>

      <template v-else>
        <section v-for="groupe in [{ titre: 'En cours', liste: enCours }, { titre: 'Terminées', liste: closes }]" :key="groupe.titre" class="flex flex-col gap-4">
          <template v-if="groupe.liste.length || groupe.titre === 'En cours'">
            <h2 class="text-[18px]/[1.4] font-bold text-af-encre">{{ groupe.titre }}</h2>
            <p v-if="!groupe.liste.length" class="rounded-[10px] border border-af-bordure bg-af-surface px-5 py-8 text-center text-[15px]/[1.5] text-af-corps">
              Aucune joute en cours pour l'instant. Revenez bientôt !
            </p>
            <div v-else class="grid gap-4 sm:grid-cols-2">
              <NuxtLink
                v-for="j in groupe.liste"
                :key="j.id"
                :to="`/activites/joutes/${j.id}`"
                class="flex flex-col gap-2 rounded-[10px] border border-af-bordure bg-af-surface p-5 transition hover:border-af-chocolat"
              >
                <p class="flex items-center gap-2 text-[13px]/[1.4] font-bold uppercase tracking-wide">
                  <span class="text-af-chocolat">{{ j.peuple_a }}</span>
                  <span class="text-af-atone">contre</span>
                  <span class="text-af-vert">{{ j.peuple_b }}</span>
                </p>
                <p class="text-[17px]/[1.4] font-bold text-af-encre">{{ j.titre }}</p>
                <p class="text-[13px]/[1.4] text-af-atone">
                  <template v-if="j.close_at">
                    Terminée le {{ date(j.close_at) }} ·
                    {{ j.vainqueur ? `victoire des ${j.vainqueur === 'a' ? j.peuple_a : j.peuple_b}` : 'match nul' }}
                  </template>
                  <template v-else>Depuis le {{ date(j.ouverture_at) }} · 3 manches de {{ j.duree_manche_heures }} h</template>
                </p>
              </NuxtLink>
            </div>
          </template>
        </section>
      </template>
    </div>
  </NuxtLayout>
</template>
