<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <!-- L'image était hotlinkée sur Unsplash ; celle du module existait
           déjà dans le dépôt. -->
      <MarcheBandeau
        :titre="$t('marche.mes_annonces.titre')"
        :sous-titre="$t('marche.mes_annonces.sous_titre')"
        :avec-aide="false"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Opafrica', vers: '/actions' },
          { libelle: 'AfroZmarket', vers: '/marche-africain' },
          { libelle: $t('marche.bandeau.annonces_titre'), vers: '/marche-africain/annonces' },
          { libelle: $t('marche.mes_annonces.titre') },
        ]"
      >
        <template #action>
          <AfricansBouton vers="/marche-africain/annonces" icone="fa-solid fa-plus">
            {{ $t('marche.hero.publier') }}
          </AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-6">

      <!-- Chargement -->
      <div v-if="chargement" class="text-center py-16">
        <div class="animate-spin rounded-full h-12 w-12 border-4 border-af-vert border-t-transparent mx-auto mb-4"></div>
        <p class="text-af-atone">{{ $t('commun.etats.chargement') }}</p>
      </div>

      <!-- Vide -->
      <div v-else-if="annonces.length === 0" class="text-center py-16 bg-af-surface rounded-lg shadow-xs">
        <font-awesome-icon :icon="['fas', 'box-open']" class="w-16 h-16 text-af-atone-2 mx-auto mb-4" />
        <h3 class="text-lg font-semibold text-af-corps mb-2">{{ $t('marche.mes_annonces.vide_titre') }}</h3>
        <p class="text-af-atone">{{ $t('marche.mes_annonces.vide_texte') }}</p>
      </div>

      <!-- Liste -->
      <div v-else class="grid gap-5 sm:grid-cols-2">
        <div
          v-for="a in annonces"
          :key="a.id"
          class="flex flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface"
        >
          <div class="relative aspect-[16/10] bg-af-fond">
            <img v-if="a.photo_url" :src="a.photo_url" :alt="a.titre" class="w-full h-full object-cover" />
  <!-- Pas de `<img src="…placeholder.jpg">` : ce fichier n'a jamais existé, si
       bien qu'une annonce sans photo affichait une image CASSÉE avec son texte
       de remplacement en travers. Un repli qui doit exister sur le disque est un
       repli qui peut manquer ; celui-ci est du balisage, il ne peut pas
       échouer. -->
            <div v-else class="grid h-full w-full place-items-center">
              <font-awesome-icon icon="fa-solid fa-image" class="text-3xl text-af-atone-2" />
            </div>
            <span class="absolute top-3 left-3 px-3 py-1 rounded-full text-xs font-semibold" :class="badgeEtat(a.etat)">
              {{ libelleEtat(a.etat) }}
            </span>
          </div>
          <div class="p-4 flex-1 flex flex-col">
            <p class="text-xs text-af-atone-2 mb-1">{{ a.sens === 'demande' ? t('marche.sens.demande_achat') : libelleTypeEchange(a.type_echange) }} · {{ a.filiere?.nom ?? a.categorie }}</p>
            <h3 class="font-semibold text-af-encre line-clamp-2 mb-2">{{ a.titre }}</h3>
            <p class="text-af-chocolat font-bold mb-4">{{ a.sens === 'demande' ? (a.prix > 0 ? t('marche.carte.budget', { prix: prixLocal(a.prix, a.devise) }) : t('marche.sens.sur_devis')) : prixLocal(a.prix, a.devise) }}</p>

            <div class="mt-auto grid grid-cols-2 gap-2">
              <NuxtLink
                :to="`/marche-africain/${a.id}`"
                class="rounded-lg border border-af-bordure px-3 py-1.5 text-center text-sm text-af-corps transition hover:border-af-chocolat hover:text-af-chocolat"
              >
                {{ $t('commun.actions.voir') }}
              </NuxtLink>
              <button
                class="rounded-lg border border-af-bordure px-3 py-1.5 text-sm text-af-corps transition hover:border-af-chocolat hover:text-af-chocolat"
                @click="ouvrirEdition(a.id)"
              >
                {{ $t('commun.actions.modifier') }}
              </button>
              <button
                v-if="a.etat === 'publiee'"
                class="rounded-lg border border-af-vert/40 px-3 py-1.5 text-sm text-af-vert transition hover:bg-af-vert/5"
                @click="marquerConclue(a.id)"
              >
                {{ $t('marche.mes_annonces.marquer_conclue') }}
              </button>
              <button
                class="rounded-lg border border-af-live/40 px-3 py-1.5 text-sm text-af-live transition hover:bg-af-live/5"
                @click="confirmerSuppression(a.id)"
              >
                {{ $t('commun.actions.supprimer') }}
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- Pagination -->
      <div v-if="totalPages > 1" class="mt-10 flex items-center justify-center gap-2">
        <button
          :disabled="page === 1"
          class="p-2 rounded-lg border border-af-bordure text-af-corps hover:bg-af-fond disabled:opacity-50"
          @click="changerPage(page - 1)"
        >
          <font-awesome-icon :icon="['fas', 'chevron-left']" class="w-4 h-4" />
        </button>
        <span class="px-4 py-2 text-sm text-af-corps">{{ $t('marche.pagination', { page, total: totalPages }) }}</span>
        <button
          :disabled="page === totalPages"
          class="p-2 rounded-lg border border-af-bordure text-af-corps hover:bg-af-fond disabled:opacity-50"
          @click="changerPage(page + 1)"
        >
          <font-awesome-icon :icon="['fas', 'chevron-right']" class="w-4 h-4" />
        </button>
      </div>
    </div>

    <!-- Modal édition -->
    <!-- Coque partagée : le Teleport maison redoublait ce qu'AfricansModale
         porte déjà (fermeture au clavier, piège de focus, blocage du
         défilement de fond), et n'en avait aucun. -->
    <AfricansModale
      :model-value="showEdition"
      :titre="$t('marche.mes_annonces.modifier_titre')"
      :sous-titre="$t('marche.modale_sous_titre')"
      icone="fa-solid fa-pen"
      taille="large"
      @update:model-value="showEdition = false"
    >
      <MarcheAnnonceForm
        v-if="annonceEnEdition"
        mode="edition"
        :annonce="annonceEnEdition"
        @success="onEditionReussie"
        @cancel="showEdition = false"
      />
    </AfricansModale>
  </NuxtLayout>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import {
  useMarcheAfricain,
  useLibellesMarche,
  type MesAnnonceItemAPI,
  type AnnonceDetailAPI,
} from '~/composables/useMarcheAfricain'

definePageMeta({ middleware: 'auth', layout: false })

const { t } = useI18n()
const { libelleTypeEchange, prixLocal } = useLibellesMarche()

useHead({ title: () => t('marche.mes_annonces.titre_page') })

const {
  chargement,
  mesAnnonces,
  obtenirAnnonce,
  conclureAnnonce,
  supprimerAnnonce,
} = useMarcheAfricain()

const annonces = ref<MesAnnonceItemAPI[]>([])
const page = ref(1)
const totalPages = ref(1)
const showEdition = ref(false)
const annonceEnEdition = ref<AnnonceDetailAPI | null>(null)

const PAR_PAGE = 12

const charger = async () => {
  const r = await mesAnnonces({ page: page.value, par_page: PAR_PAGE })
  if (r) {
    annonces.value = r.annonces
    totalPages.value = r.total_pages
  }
}

const changerPage = (p: number) => {
  if (p >= 1 && p <= totalPages.value) {
    page.value = p
    charger()
    window.scrollTo({ top: 0, behavior: 'smooth' })
  }
}

const libelleEtat = (etat: string): string => {
  const map: Record<string, string> = {
    publiee: 'marche.etats.publiee',
    conclue: 'marche.etats.conclue',
    suspendue: 'marche.etats.suspendue',
    expiree: 'marche.etats.expiree',
    brouillon: 'marche.etats.brouillon',
    en_attente: 'marche.etats.en_attente',
    supprimee: 'marche.etats.supprimee',
  }
  return map[etat] ? t(map[etat]) : etat
}

const badgeEtat = (etat: string): string => {
  switch (etat) {
    case 'publiee': return 'bg-af-vert text-white'
    case 'conclue': return 'border border-af-bordure bg-af-surface text-af-corps'
    case 'suspendue': return 'bg-af-live text-white'
    default: return 'bg-af-chocolat text-white'
  }
}

const ouvrirEdition = async (id: string) => {
  const detail = await obtenirAnnonce(id)
  if (detail) {
    annonceEnEdition.value = detail
    showEdition.value = true
  }
}

const onEditionReussie = async () => {
  showEdition.value = false
  annonceEnEdition.value = null
  await charger()
}

const marquerConclue = async (id: string) => {
  if (!confirm(t('marche.mes_annonces.confirmer_conclure'))) return
  const ok = await conclureAnnonce(id)
  if (ok) await charger()
}

const confirmerSuppression = async (id: string) => {
  if (!confirm(t('marche.mes_annonces.confirmer_supprimer'))) return
  const ok = await supprimerAnnonce(id)
  if (ok) await charger()
}

onMounted(charger)
</script>
