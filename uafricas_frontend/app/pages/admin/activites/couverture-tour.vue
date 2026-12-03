<script setup lang="ts">
/**
 * Couverture du Tour d'Afrique (feature 020) : combien d'épreuves jouables
 * chaque pays de la carte compte, par type de réponse. Un pays sous le seuil
 * reste « bientôt » : le Tour ne le propose pas tant qu'il n'est pas enrichi.
 */
import { messageErreurAdminJeu } from '~/composables/useAdminJeu'
import {
  CLASSES_STATUT_TOUR,
  LIBELLES_STATUT_TOUR,
  type CouvertureTour,
} from '~/composables/useAdminTour'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const { chargerCouverture } = useAdminTour()

const couverture = ref<CouvertureTour | null>(null)
const chargement = ref(true)
const erreur = ref('')

const charger = async () => {
  chargement.value = true
  erreur.value = ''
  try {
    couverture.value = await chargerCouverture()
  }
  catch (e) {
    erreur.value = messageErreurAdminJeu(e, 'Impossible de charger la couverture du Tour.')
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)

/** « Bientôt » d'abord (ce qui reste à enrichir), puis par nom. */
const paysTries = computed(() =>
  [...(couverture.value?.pays ?? [])].sort((a, b) => {
    if (a.statut !== b.statut) return a.statut === 'bientot' ? -1 : 1
    return a.nom.localeCompare(b.nom, 'fr')
  }),
)
</script>

<template>
  <div>
    <AdminPageHeader titre="Couverture du Tour" sous-titre="Les épreuves jouables de chaque pays de la carte d'Afrique">
      <template #actions>
        <button type="button" class="btn btn-ghost btn-sm" :disabled="chargement" @click="charger">
          <font-awesome-icon icon="arrows-rotate" class="mr-1" /> Actualiser
        </button>
      </template>
    </AdminPageHeader>

    <div v-if="erreur" class="alert alert-error mb-4 text-sm" role="alert">{{ erreur }}</div>

    <div v-if="chargement && !couverture" class="flex justify-center py-16">
      <span class="loading loading-spinner loading-lg" />
    </div>

    <template v-else-if="couverture">
      <div class="stats stats-vertical sm:stats-horizontal shadow-sm bg-base-100 mb-4 w-full">
        <div class="stat">
          <div class="stat-title">Pays prêts</div>
          <div class="stat-value text-success">{{ couverture.resume.prets }}</div>
          <div class="stat-desc">jouables au Tour</div>
        </div>
        <div class="stat">
          <div class="stat-title">Pays bientôt</div>
          <div class="stat-value text-warning">{{ couverture.resume.bientot }}</div>
          <div class="stat-desc">à enrichir</div>
        </div>
        <div class="stat">
          <div class="stat-title">Seuil</div>
          <div class="stat-value">{{ couverture.seuil }}</div>
          <div class="stat-desc">épreuves jouables par pays</div>
        </div>
      </div>

      <div class="alert mb-4 text-sm">
        <font-awesome-icon icon="circle-info" />
        <span>
          Un pays « bientôt » n'est pas jouable au Tour : il compte moins de {{ couverture.seuil }} épreuves jouables.
          Pour l'enrichir, dérivez ou saisissez des épreuves rattachées à ce pays depuis la
          <NuxtLink to="/admin/activites/revue" class="link link-primary">revue des épreuves</NuxtLink>
          ou la
          <NuxtLink to="/admin/activites/epreuves" class="link link-primary">liste des épreuves</NuxtLink>,
          puis acceptez-les.
        </span>
      </div>

      <div class="overflow-x-auto rounded-box bg-base-100 shadow-sm">
        <table class="table table-sm">
          <thead>
            <tr>
              <th>Pays</th>
              <th class="text-right">Choix</th>
              <th class="text-right">Carte</th>
              <th class="text-right">Ordre</th>
              <th class="text-right">Paires</th>
              <th class="text-right">Total</th>
              <th>Statut</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="p in paysTries" :key="p.iso">
              <td>
                <span class="font-medium">{{ p.nom }}</span>
                <span class="ml-1 text-xs uppercase opacity-50">{{ p.iso }}</span>
              </td>
              <td class="text-right tabular-nums">{{ p.par_type.choix }}</td>
              <td class="text-right tabular-nums">{{ p.par_type.carte }}</td>
              <td class="text-right tabular-nums">{{ p.par_type.ordre }}</td>
              <td class="text-right tabular-nums">{{ p.par_type.paires }}</td>
              <td class="text-right font-semibold tabular-nums">{{ p.total }}</td>
              <td>
                <span class="badge badge-sm" :class="CLASSES_STATUT_TOUR[p.statut]">
                  {{ LIBELLES_STATUT_TOUR[p.statut] }}
                </span>
              </td>
            </tr>
            <tr v-if="!paysTries.length">
              <td colspan="7" class="py-8 text-center opacity-60">Aucun pays à afficher.</td>
            </tr>
          </tbody>
        </table>
      </div>
    </template>
  </div>
</template>
