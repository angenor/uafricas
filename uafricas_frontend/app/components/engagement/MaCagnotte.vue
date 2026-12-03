<script setup lang="ts">
/**
 * Cagnotte de soutien du membre : Tailwind v4 pur.
 *
 * Deux mentions y sont **obligatoires**, pas décoratives :
 * le versement n'est pas disponible : afficher un solde sans le dire
 *   laisserait croire à un retrait imminent ;
 * la part issue de paiements simulés, qui disparaîtra à la mise en service du
 *   paiement réel. La purge ne doit surprendre personne.
 */
import { onMounted, ref } from 'vue'
import { useCadeaux, formaterMontant, type Cagnotte } from '~/composables/useCadeaux'

const { obtenirMaCagnotte } = useCadeaux()
const cagnotte = ref<Cagnotte | null>(null)
const chargement = ref(true)

onMounted(async () => {
  try {
    cagnotte.value = await obtenirMaCagnotte()
  } catch {
    cagnotte.value = null
  } finally {
    chargement.value = false
  }
})
</script>

<template>
  <section v-if="!chargement && cagnotte" class="space-y-3">
    <h2 class="font-oswald text-xl font-bold text-af-encre">Ma cagnotte</h2>

    <div class="rounded-lg border border-af-bordure p-5 bg-custom-chocolat/5">
      <p class="text-xs uppercase tracking-wide text-af-atone">Montant cumulé</p>
      <p class="mt-1 font-oswald text-4xl font-bold text-custom-chocolat">
        {{ formaterMontant(cagnotte.montant_cumule, cagnotte.devise) }}
      </p>
      <p class="mt-1 text-xs text-af-atone">
        Part des cadeaux « soutien financier » qui vous revient.
      </p>

      <!-- Un solde affiché sans cette mention se lit comme un solde retirable. -->
      <p
        v-if="!cagnotte.versement_disponible"
        class="mt-4 flex items-start gap-2 rounded-lg bg-white/70 px-3 py-2.5 text-xs leading-relaxed text-af-corps"
      >
        <font-awesome-icon icon="fa-solid fa-circle-info" class="mt-0.5 shrink-0 text-af-atone" />
        <span>
          <strong>Le versement n'est pas encore disponible.</strong>
          Votre cagnotte s'accumule et sera versable dès la mise en service des
          paiements réels.
        </span>
      </p>

      <p
        v-if="cagnotte.part_simulee > 0"
        class="mt-2 flex items-start gap-2 rounded-lg bg-af-or/15 px-3 py-2.5 text-xs leading-relaxed text-af-chocolat"
      >
        <font-awesome-icon
          icon="fa-solid fa-triangle-exclamation"
          class="mt-0.5 shrink-0 text-af-chocolat"
        />
        <span>
          Dont <strong>{{ formaterMontant(cagnotte.part_simulee, cagnotte.devise) }}</strong>
          issus de paiements simulés (phase de test). Ce montant, et les points
          correspondants, seront retirés à la mise en service du paiement réel.
        </span>
      </p>
    </div>
  </section>
</template>
