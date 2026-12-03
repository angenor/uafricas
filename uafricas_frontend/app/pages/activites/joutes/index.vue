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

    <template #rail>
      <JeuRailAffrontements
        actuel="/activites/joutes"
        :astuces="['Choisissez votre camp : il vaut pour toute la joute.', 'Une réplique par manche, relue avant publication.', 'La réplique la plus votée fait gagner la manche à son camp.']"
      />
    </template>

    <div class="flex flex-col gap-10 pb-24">
      <JeuEnTeteJeu
        sur-titre="Alliances à plaisanterie"
        titre="Bataille des alliances"
        accroche="Deux peuples, trois manches : la meilleure réplique gagne."
        :images="['/medias-jeu/culture/talking-drum.jpg', '/medias-jeu/culture/kora.jpg']"
        :regles="['Un camp', 'Une réplique', 'Un vote']"
        :stats="[{ valeur: enCours.length, libelle: enCours.length > 1 ? 'joutes en cours' : 'joute en cours' }]"
      />

      <p v-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>
      <div v-if="chargement" class="grid gap-4 sm:grid-cols-2">
        <div v-for="i in 2" :key="i" class="h-40 animate-pulse rounded-[18px] bg-af-bordure" />
      </div>

      <template v-else>
        <section class="flex flex-col gap-4" aria-labelledby="titre-joutes-en-cours">
          <h2 id="titre-joutes-en-cours" class="flex items-center gap-2 text-[20px]/[1.3] font-extrabold text-af-encre">
            <span v-if="enCours.length" class="size-2.5 animate-pulse rounded-full bg-af-live" aria-hidden="true" />
            En jeu maintenant
          </h2>
          <JeuEtatVide v-if="!enCours.length" titre="Pas de joute en ce moment." texte="La prochaine arrive bientôt. Revoyez les dernières en attendant.">
            <JeuBoutonJeu variante="contour" icone="fa-solid fa-gamepad" vers="/activites">Autres jeux</JeuBoutonJeu>
          </JeuEtatVide>
          <ul v-else class="grid gap-4 sm:grid-cols-2" role="list">
            <li v-for="j in enCours" :key="j.id">
              <NuxtLink
                :to="`/activites/joutes/${j.id}`"
                class="group relative isolate flex flex-col overflow-hidden rounded-[18px] text-white shadow-[0_6px_0_rgb(0_0_0/0.12)] transition hover:-translate-y-1 active:translate-y-1"
              >
                <div class="absolute inset-0 -z-10 bg-[#14131C]" aria-hidden="true" />
                <div class="absolute inset-0 -z-10 bg-linear-to-r from-af-chocolat/90 via-transparent to-af-vert/90" aria-hidden="true" />
                <div class="grid grid-cols-[1fr_auto_1fr] items-center gap-2 px-4 pt-5 pb-3">
                  <span class="flex flex-col items-center gap-1.5">
                    <span class="grid size-12 place-items-center rounded-[14px] border-2 border-white bg-af-chocolat text-[20px] font-extrabold" aria-hidden="true">{{ j.peuple_a.charAt(0) }}</span>
                    <span class="text-[14px] font-extrabold">{{ j.peuple_a }}</span>
                  </span>
                  <span class="text-[22px] font-extrabold text-af-or">VS</span>
                  <span class="flex flex-col items-center gap-1.5">
                    <span class="grid size-12 place-items-center rounded-[14px] border-2 border-white bg-af-vert text-[20px] font-extrabold" aria-hidden="true">{{ j.peuple_b.charAt(0) }}</span>
                    <span class="text-[14px] font-extrabold">{{ j.peuple_b }}</span>
                  </span>
                </div>
                <div class="flex items-center justify-between gap-2 bg-black/25 px-4 py-2.5">
                  <span class="truncate text-[13.5px] font-bold">{{ j.titre }}</span>
                  <span class="inline-flex shrink-0 items-center gap-1.5 rounded-full bg-af-orange px-3 py-1 text-[12.5px] font-extrabold text-af-encre">Répliquer <font-awesome-icon icon="fa-solid fa-arrow-right" /></span>
                </div>
              </NuxtLink>
            </li>
          </ul>
        </section>

        <section v-if="closes.length" class="flex flex-col gap-3" aria-labelledby="titre-joutes-finies">
          <h2 id="titre-joutes-finies" class="flex items-center gap-2 text-[20px]/[1.3] font-extrabold text-af-encre">
            <font-awesome-icon icon="fa-solid fa-trophy" class="text-af-or" /> Dernières joutes
          </h2>
          <ul class="grid gap-3 sm:grid-cols-2" role="list">
            <li v-for="j in closes" :key="j.id">
              <NuxtLink :to="`/activites/joutes/${j.id}`" class="flex items-center gap-3 rounded-[16px] border border-af-bordure bg-af-surface p-3 transition hover:border-af-chocolat/50 hover:shadow-md">
                <span
                  class="grid size-11 shrink-0 place-items-center rounded-[12px] text-[18px] font-extrabold text-white"
                  :class="j.vainqueur === 'a' ? 'bg-af-chocolat' : j.vainqueur === 'b' ? 'bg-af-vert' : 'bg-af-atone'"
                  aria-hidden="true"
                >
                  <font-awesome-icon v-if="j.vainqueur" icon="fa-solid fa-crown" />
                  <template v-else>=</template>
                </span>
                <span class="flex min-w-0 flex-col">
                  <span class="truncate text-[14.5px] font-extrabold text-af-encre">
                    {{ j.vainqueur ? `Victoire des ${j.vainqueur === 'a' ? j.peuple_a : j.peuple_b}` : 'Match nul' }}
                  </span>
                  <span class="truncate text-[12.5px] text-af-atone">{{ j.peuple_a }} contre {{ j.peuple_b }} · {{ date(j.close_at!) }}</span>
                </span>
              </NuxtLink>
            </li>
          </ul>
        </section>
      </template>
    </div>
  </NuxtLayout>
</template>
