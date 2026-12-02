<script setup lang="ts">
/**
 * Page d'une bataille photo (feature 016, FR-013) : la manche en cours, le
 * classement des photos par cote Elo et l'historique des manches.
 */
import type { BataillePubliqueAPI } from '~/composables/useJeuFil'
import { lireErreurJeuFil } from '~/composables/useJeuFil'
import { urlMedia } from '~/utils/media'
import { libelleProjet } from '~/utils/projetsAfricans'

definePageMeta({ layout: false })

const route = useRoute()
const { obtenirBataille } = useJeuFil()

const page = ref<BataillePubliqueAPI | null>(null)
const chargement = ref(true)
const erreur = ref('')

useHead(() => ({
  title: page.value ? `${page.value.bataille.titre} | Batailles photo | AfricanS` : 'Bataille photo | AfricanS',
}))

const ISSUES: Record<string, string> = {
  tenant: 'Tenant',
  challenger: 'Challenger',
  egalite: 'Égalité',
  sans_voix: 'Sans voix',
  annulee: 'Annulée',
}

const charger = async () => {
  try {
    page.value = await obtenirBataille(route.params.id as string)
  }
  catch (e) {
    erreur.value = lireErreurJeuFil(e).statut === 404
      ? 'Cette bataille n\'existe pas ou n\'est plus publiée.'
      : lireErreurJeuFil(e).message
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)

const date = (iso: string | null) => iso
  ? new Date(iso).toLocaleDateString('fr-FR', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })
  : 'en cours'
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Activités', vers: '/activites' },
          { libelle: 'Batailles photo', vers: '/activites/batailles' },
          { libelle: page?.bataille.titre ?? 'Bataille' },
        ]"
      />
    </template>

    <div class="flex flex-col gap-8 pb-24">
      <div v-if="chargement" class="h-96 animate-pulse rounded-[10px] bg-af-bordure" />
      <p v-else-if="erreur" class="rounded-[10px] border border-af-bordure bg-af-surface px-5 py-8 text-center text-[15px]/[1.5] text-af-corps" role="alert">
        {{ erreur }}
      </p>

      <template v-else-if="page">
        <header>
          <p v-if="page.bataille.projet_servi" class="text-[12px]/[1.4] font-bold uppercase tracking-wide text-af-vert">
            Projet {{ page.bataille.projet_servi }} · {{ libelleProjet(page.bataille.projet_servi) }}
          </p>
          <h1 class="text-[24px]/[1.3] font-bold text-af-encre">{{ page.bataille.titre }}</h1>
          <p class="mt-1 text-[15px]/[1.6] text-af-corps">{{ page.bataille.question }}</p>
        </header>

        <section v-if="page.carte" class="max-w-xl">
          <JeuFilCarteBatailleFil :carte="{ id: `manche:${page.carte.manche.id}`, ...page.carte }" />
        </section>

        <section v-else-if="page.champion" class="max-w-xl overflow-hidden rounded-[10px] border border-af-bordure bg-af-surface">
          <img :src="urlMedia(page.champion.vignette_url) ?? ''" :alt="page.champion.libelle" class="aspect-[16/9] w-full object-cover">
          <p class="flex items-center gap-2 p-4 text-[16px]/[1.4] font-bold text-af-encre">
            <font-awesome-icon icon="fa-solid fa-crown" class="text-af-orange" />
            {{ page.champion.libelle }}, champion de la bataille
          </p>
        </section>

        <section class="flex flex-col gap-3">
          <h2 class="text-[18px]/[1.4] font-bold text-af-encre">Classement</h2>
          <p class="text-[13px]/[1.5] text-af-atone">
            La cote monte à chaque vote gagné, d'autant plus que l'adversaire était bien classé.
          </p>
          <ol class="flex flex-col divide-y divide-af-bordure overflow-hidden rounded-[10px] border border-af-bordure bg-af-surface">
            <li v-for="(l, i) in page.classement" :key="l.photo_id" class="flex items-center gap-3 px-4 py-2.5">
              <span class="w-6 text-right text-[14px] font-bold tabular-nums text-af-atone">{{ i + 1 }}</span>
              <img :src="urlMedia(l.vignette_url) ?? ''" alt="" loading="lazy" class="size-11 shrink-0 rounded-md object-cover">
              <span class="min-w-0 flex-1">
                <span class="block truncate text-[14px]/[1.4] font-semibold text-af-encre">{{ l.libelle }}</span>
                <span class="text-[12px]/[1.4] text-af-atone">
                  {{ l.manches_gagnees }} manche{{ l.manches_gagnees > 1 ? 's' : '' }} gagnée{{ l.manches_gagnees > 1 ? 's' : '' }} sur {{ l.manches_jouees }}
                  <template v-if="l.serie > 0"> · série de {{ l.serie }}</template>
                </span>
              </span>
              <span class="text-[15px] font-bold tabular-nums text-af-chocolat">{{ l.elo }}</span>
            </li>
          </ol>
        </section>

        <section v-if="page.historique.length" class="flex flex-col gap-3">
          <h2 class="text-[18px]/[1.4] font-bold text-af-encre">Manches</h2>
          <div class="overflow-x-auto rounded-[10px] border border-af-bordure bg-af-surface">
            <table class="w-full min-w-[560px] text-left text-[13px]/[1.4]">
              <thead class="text-[11px] uppercase tracking-wide text-af-atone">
                <tr>
                  <th class="px-4 py-2 font-semibold">N°</th>
                  <th class="px-4 py-2 font-semibold">Tenant</th>
                  <th class="px-4 py-2 font-semibold">Challenger</th>
                  <th class="px-4 py-2 font-semibold">Votes</th>
                  <th class="px-4 py-2 font-semibold">Issue</th>
                  <th class="px-4 py-2 font-semibold">Close</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-af-bordure text-af-corps">
                <tr v-for="h in page.historique" :key="h.numero">
                  <td class="px-4 py-2 tabular-nums">{{ h.numero }}</td>
                  <td class="px-4 py-2" :class="h.issue === 'tenant' ? 'font-bold text-af-encre' : ''">{{ h.tenant }}</td>
                  <td class="px-4 py-2" :class="h.issue === 'challenger' ? 'font-bold text-af-encre' : ''">{{ h.challenger }}</td>
                  <td class="px-4 py-2 tabular-nums">{{ h.voix_tenant }} – {{ h.voix_challenger }}</td>
                  <td class="px-4 py-2">{{ h.issue ? ISSUES[h.issue] : 'En cours' }}</td>
                  <td class="px-4 py-2 text-af-atone">{{ date(h.close_at) }}</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>
      </template>
    </div>
  </NuxtLayout>
</template>
