<script setup lang="ts">
/**
 * Page d'une bataille photo (feature 016, FR-013) dans le gabarit de l'arène :
 * l'en-tête, la manche en cours en grand, les photos qui attendent leur tour,
 * les manches jouées. Les deux photos en lice ne sont pas dans le classement
 * (leur cote bouge à chaque voix et trahirait qui mène).
 */
import type { BataillePubliqueAPI } from '~/composables/useJeuFil'
import { lireErreurJeuFil, tempsRestant } from '~/composables/useJeuFil'
import { urlMedia } from '~/utils/media'

definePageMeta({ layout: false })

const route = useRoute()
const { obtenirBataille } = useJeuFil()

const page = ref<BataillePubliqueAPI | null>(null)
const chargement = ref(true)
const erreur = ref('')

useHead(() => ({
  title: page.value ? `${page.value.bataille.titre} | Batailles photo | AfricanS` : 'Bataille photo | AfricanS',
}))

/** Issues sans vainqueur, dites en une pastille. */
const ISSUES_NEUTRES: Record<string, string> = {
  egalite: 'égalité',
  sans_voix: 'sans voix',
  annulee: 'annulée',
}

const manche = computed(() => page.value?.carte?.manche ?? null)
const imagesEnTete = computed(() => {
  const m = manche.value
  if (m) return [urlMedia(m.tenant.vignette_url), urlMedia(m.challenger.vignette_url)].filter((x): x is string => !!x)
  const c = page.value?.champion
  return c ? [urlMedia(c.vignette_url)].filter((x): x is string => !!x) : []
})
const manchesCloses = computed(() => page.value?.historique.filter(h => h.issue).length ?? 0)
const statsEnTete = computed(() => {
  const p = page.value
  if (!p) return []
  const m = manche.value
  return [
    ...(m ? [{ valeur: m.voix_total.toLocaleString('fr-FR'), libelle: m.voix_total > 1 ? 'votes' : 'vote' }] : []),
    ...(m ? [{ valeur: tempsRestant(m.echeance_at), libelle: 'fin de manche' }] : []),
    { valeur: p.classement.length + (m ? 2 : 0), libelle: 'photos en lice' },
    ...(manchesCloses.value ? [{ valeur: manchesCloses.value, libelle: manchesCloses.value > 1 ? 'manches jouées' : 'manche jouée' }] : []),
  ]
})
/** Le rang n'a de sens qu'une fois des manches jouées : avant, toutes les cotes sont égales. */
const rangsParlants = computed(() => manchesCloses.value > 0)
const MEDAILLES = ['bg-af-or text-[#3a2200]', 'bg-[#c9ced6] text-af-encre', 'bg-[#d08a54] text-white']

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

// Aperçu sur les réseaux : chargé au rendu serveur, seul HTML que lisent leurs
// robots (le contenu de la page, lui, se charge dans le navigateur).
const { data: apercu } = await useAsyncData(`apercu-bataille-${route.params.id}`, () => obtenirBataille(route.params.id as string))
useApercuSocial(() => apercu.value && {
  titre: `${apercu.value.bataille.titre} : qui l’emporte ?`,
  description: apercu.value.bataille.question,
  image: apercu.value.champion?.vignette_url ?? apercu.value.carte?.manche.tenant.vignette_url,
})

</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Activités', vers: '/activites' },
          { libelle: 'Qui l\'emporte ?', vers: '/activites/batailles' },
          { libelle: page?.bataille.titre ?? 'Bataille' },
        ]"
      />
    </template>

    <template #rail>
      <JeuRailAffrontements
        actuel="/activites/batailles"
        :astuces="[
          'Un vote par manche : les pourcentages s\'affichent après le vôtre.',
          'La photo qui l\'emporte reste en lice et affronte la suivante.',
          'Battre une photo bien classée fait monter la cote plus vite.',
        ]"
      />
    </template>

    <div class="flex flex-col gap-10 pb-24">
      <div v-if="chargement" class="h-96 animate-pulse rounded-lg bg-af-bordure" />
      <JeuEtatVide v-else-if="erreur" titre="Cette bataille s'est envolée." :texte="erreur">
        <JeuBoutonJeu icone="fa-solid fa-fire" vers="/activites/batailles">Les autres batailles</JeuBoutonJeu>
      </JeuEtatVide>

      <template v-else-if="page">
        <JeuEnTeteJeu
          :sur-titre="manche ? `Qui l'emporte ? · manche ${manche.numero}` : 'Qui l\'emporte ? · terminée'"
          :titre="page.bataille.titre"
          :accroche="page.bataille.question"
          :images="imagesEnTete"
          :regles="manche ? ['Touchez votre photo', 'Un vote par manche', 'La gagnante reste'] : []"
          :stats="statsEnTete"
        >
          <template #action>
            <CommonBoutonPartager sombre :texte="`${page.bataille.titre} : qui l’emporte ? Votez sur AfricanS`" />
          </template>
        </JeuEnTeteJeu>

        <section v-if="page.carte" aria-label="La manche en cours" class="w-full max-w-3xl">
          <JeuFilCarteBatailleFil arene :carte="{ id: `manche:${page.carte.manche.id}`, ...page.carte }" />
        </section>

        <section
          v-else-if="page.champion"
          class="relative max-w-3xl overflow-hidden rounded-lg border-2 border-af-or/60 bg-af-surface"
          aria-label="La championne"
        >
          <img :src="urlMedia(page.champion.vignette_url) ?? ''" :alt="page.champion.libelle" class="aspect-[16/9] w-full object-cover">
          <div class="flex items-center gap-3 p-4">
            <span class="grid size-12 shrink-0 place-items-center rounded-full bg-af-or text-[20px] text-[#3a2200]" aria-hidden="true">
              <font-awesome-icon icon="fa-solid fa-crown" />
            </span>
            <span class="flex min-w-0 flex-col">
              <span class="text-[12px] font-bold tracking-[0.08em] text-af-chocolat uppercase">Championne</span>
              <span class="truncate text-[20px]/[1.2] font-bold text-af-encre">{{ page.champion.libelle }}</span>
            </span>
          </div>
        </section>

        <section v-if="page.classement.length" class="flex flex-col gap-4" aria-labelledby="titre-pretendantes">
          <h2 id="titre-pretendantes" class="flex items-center gap-2 text-[20px]/[1.3] font-bold text-af-encre">
            <font-awesome-icon :icon="page.carte ? 'fa-solid fa-hourglass-half' : 'fa-solid fa-trophy'" class="text-af-orange" />
            {{ page.carte ? 'Elles attendent leur tour' : 'Le classement' }}
            <span class="rounded-full bg-af-bordure px-2.5 py-0.5 text-[13px] font-bold tabular-nums text-af-corps">{{ page.classement.length }}</span>
          </h2>
          <ol class="grid grid-cols-3 gap-3 sm:grid-cols-4 xl:grid-cols-5" role="list">
            <li v-for="(l, i) in page.classement" :key="l.photo_id" class="flex min-w-0 flex-col gap-1.5">
              <span class="relative">
                <img :src="urlMedia(l.vignette_url) ?? ''" :alt="l.libelle" loading="lazy" class="aspect-square w-full rounded-lg object-cover">
                <span
                  v-if="rangsParlants"
                  class="absolute top-1.5 left-1.5 grid size-7 place-items-center rounded-full text-[12.5px] font-bold shadow-md ring-2 ring-white"
                  :class="MEDAILLES[i] ?? 'bg-af-encre/80 text-white'"
                >{{ i + 1 }}</span>
                <span v-if="l.serie > 0" class="absolute right-1.5 bottom-1.5 inline-flex items-center gap-1 rounded-full bg-af-or px-2 py-0.5 text-[11px] font-bold text-[#3a2200]">
                  <font-awesome-icon icon="fa-solid fa-crown" /> {{ l.serie }}
                </span>
              </span>
              <span class="truncate text-[13.5px]/[1.3] font-bold text-af-encre">{{ l.libelle }}</span>
              <span v-if="rangsParlants" class="text-[12px]/[1.3] text-af-atone">
                cote <span class="font-bold tabular-nums text-af-chocolat">{{ l.elo }}</span> · {{ l.manches_gagnees }}/{{ l.manches_jouees }}
              </span>
            </li>
          </ol>
        </section>

        <section v-if="manchesCloses" class="flex flex-col gap-4" aria-labelledby="titre-manches">
          <h2 id="titre-manches" class="flex items-center gap-2 text-[20px]/[1.3] font-bold text-af-encre">
            <font-awesome-icon icon="fa-solid fa-clock-rotate-left" class="text-af-orange" />
            Les manches
          </h2>
          <ol class="flex flex-col gap-2" role="list">
            <li
              v-for="h in page.historique.filter(x => x.issue)"
              :key="h.numero"
              class="grid grid-cols-[auto_1fr_auto_1fr] items-center gap-2 rounded-lg border border-af-bordure bg-af-surface px-3 py-2.5 text-[13.5px]/[1.3] sm:gap-3 sm:px-4"
            >
              <span class="grid size-8 place-items-center rounded-full bg-af-bordure text-[12px] font-bold tabular-nums text-af-corps" :aria-label="`Manche ${h.numero}`">{{ h.numero }}</span>
              <span class="truncate text-right" :class="h.issue === 'tenant' ? 'font-bold text-af-encre' : 'text-af-atone'">
                <font-awesome-icon v-if="h.issue === 'tenant'" icon="fa-solid fa-crown" class="mr-1 text-af-or" />{{ h.tenant }}
              </span>
              <span class="rounded-full px-2.5 py-1 text-center text-[12.5px] font-bold tabular-nums" :class="ISSUES_NEUTRES[h.issue!] ? 'bg-af-bordure text-af-corps' : 'bg-af-orange/15 text-af-chocolat'">
                {{ ISSUES_NEUTRES[h.issue!] ?? `${h.voix_tenant} – ${h.voix_challenger}` }}
              </span>
              <span class="truncate" :class="h.issue === 'challenger' ? 'font-bold text-af-encre' : 'text-af-atone'">
                {{ h.challenger }}<font-awesome-icon v-if="h.issue === 'challenger'" icon="fa-solid fa-crown" class="ml-1 text-af-or" />
              </span>
            </li>
          </ol>
        </section>
      </template>
    </div>
  </NuxtLayout>
</template>
