<script setup lang="ts">
definePageMeta({ layout: false })

const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { listerAvis, cloturerAvis, supprimerAvis } = useRetrouvAmis()
const { t } = useI18n()
const { formaterDate } = useFormatLocale()

const avisListe = ref<any[]>([])
const chargement = ref(false)
const filtreEtat = ref('tous')
const page = ref(1)
const parPage = ref(9)
const total = ref(0)

// `libelle` = clé de traduction
const optionsEtat = [
  { valeur: 'tous', libelle: 'amis.etats_avis.tous' },
  { valeur: 'actif', libelle: 'amis.mes_recherches.actifs' },
  { valeur: 'cloture', libelle: 'amis.mes_recherches.clotures' },
  { valeur: 'suspendu', libelle: 'amis.mes_recherches.suspendus' },
]

const totalPages = computed(() => Math.ceil(total.value / parPage.value))

const chargerAvis = async () => {
  chargement.value = true
  try {
    const params: Record<string, any> = {
      page: page.value,
      par_page: parPage.value,
    }
    if (filtreEtat.value !== 'tous') {
      params.etat = filtreEtat.value
    }
    const res = await listerAvis(params)
    avisListe.value = res.avis ?? []
    total.value = res.total ?? 0
  }
  catch {
    avisListe.value = []
  }
  finally {
    chargement.value = false
  }
}

const onFiltrerEtat = (etat: string) => {
  filtreEtat.value = etat
  page.value = 1
  chargerAvis()
}

const onChangerPage = (nouvellePage: number) => {
  page.value = nouvellePage
  chargerAvis()
}

const onVoir = (slug: string) => {
  navigateTo(`/retrouve-amis/public/${slug}`)
}

const onModifier = (id: string) => {
  navigateTo(`/retrouve-amis/nouveau?id=${id}`)
}

// ── Cloture ─────────────────────────────────────────────────
const confirmationCloture = ref<string | null>(null)

const onDemanderCloture = (id: string) => {
  confirmationCloture.value = id
}

const onAnnulerCloture = () => {
  confirmationCloture.value = null
}

const onConfirmerCloture = async () => {
  if (!confirmationCloture.value) return
  try {
    await cloturerAvis(confirmationCloture.value)
    confirmationCloture.value = null
    chargerAvis()
  }
  catch {
    // erreur geree par le composable
  }
}

// ── Suppression ─────────────────────────────────────────────
const confirmationSuppression = ref<string | null>(null)

const onDemanderSuppression = (id: string) => {
  confirmationSuppression.value = id
}

const onAnnulerSuppression = () => {
  confirmationSuppression.value = null
}

const onConfirmerSuppression = async () => {
  if (!confirmationSuppression.value) return
  try {
    await supprimerAvis(confirmationSuppression.value)
    confirmationSuppression.value = null
    chargerAvis()
  }
  catch {
    // erreur geree par le composable
  }
}

const badgeCouleur = (etat: string): string => {
  switch (etat) {
    case 'actif': return 'bg-af-vert/10 text-af-vert'
    case 'cloture': return 'bg-af-fond text-af-corps'
    case 'suspendu': return 'bg-af-chocolat/10 text-af-chocolat'
    default: return 'bg-af-fond text-af-corps'
  }
}

const labelRelation = (type: string | null, autre: string | null): string | null => {
  if (!type) return null
  if (type === 'autre') return autre ? t('amis.formulaire.autre_precision', { precision: autre }) : t('amis.relations.autre')
  const map: Record<string, string> = {
    amis_enfance: 'amis.relations.amis_enfance',
    amis_ecole: 'amis.relations.amis_ecole',
    collegue: 'amis.relations.collegue',
    connaissance: 'amis.relations.connaissance',
    frere_soeur: 'amis.relations.frere_soeur',
    parent: 'amis.relations.parent',
  }
  return map[type] ? t(map[type]) : type
}

/** Libellé traduit de l'état d'un avis (valeur brute si inconnue). */
const libelleEtat = (etat: string): string => {
  const map: Record<string, string> = {
    actif: 'amis.etats_avis.actif',
    cloture: 'amis.etats_avis.cloture',
    suspendu: 'amis.etats_avis.suspendu',
  }
  return map[etat] ? t(map[etat]) : etat
}

onMounted(() => {
  if (!userStore.isAuthenticated) {
    redirigerVersConnexion()
    return
  }
  chargerAvis()
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <!-- L'image était hotlinkée sur Unsplash ; le hero local du module
           existait déjà. -->
      <AfricansBandeauModule
        :titre="t('amis.nav.mes_recherches')"
        :sous-titre="t('amis.mes_recherches.sous_titre')"
        image="/images/africans/heros/hero-africonnect.jpg"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Africarise', vers: '/africa-culture' },
          { libelle: 'Africonnect', vers: '/retrouve-amis' },
          { libelle: t('amis.nav.mes_recherches') },
        ]"
      >
        <template #action>
          <AfricansBouton vers="/retrouve-amis/nouveau" icone="fa-solid fa-plus">
            {{ t('amis.nav.nouvel_avis') }}
          </AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="min-w-0">
        <!-- Barre de filtres -->
        <div class="bg-af-surface rounded-lg shadow-sm border border-af-bordure p-3 mb-6">
          <div class="flex items-center gap-3">
            <label for="filtre-etat" class="text-sm font-medium text-af-corps shrink-0">
              {{ t('amis.mes_recherches.etat') }}
            </label>
            <select
              id="filtre-etat"
              :value="filtreEtat"
              class="block w-full sm:w-56 px-3 py-2 bg-af-surface border border-af-bordure rounded-lg text-sm text-af-corps focus:outline-none focus:ring-2 focus:border-af-chocolat focus:border-af-chocolat"
              @change="onFiltrerEtat(($event.target as HTMLSelectElement).value)"
            >
              <option v-for="opt in optionsEtat" :key="opt.valeur" :value="opt.valeur">
                {{ t(opt.libelle) }}
              </option>
            </select>
          </div>
        </div>

        <!-- Chargement -->
        <div v-if="chargement" class="flex items-center justify-center py-20">
          <font-awesome-icon :icon="['fas', 'spinner']" class="text-3xl text-af-chocolat animate-spin" />
        </div>

        <!-- Etat vide -->
        <div v-else-if="avisListe.length === 0" class="bg-af-surface rounded-lg shadow-sm border border-af-bordure p-12 text-center">
          <div class="w-20 h-20 mx-auto mb-6 bg-af-fond text-af-atone-2 rounded-full flex items-center justify-center">
            <font-awesome-icon :icon="['fas', 'users-slash']" class="text-3xl" />
          </div>
          <h3 class="text-xl font-semibold text-af-corps mb-2">
            {{ t('amis.mes_recherches.vide_titre') }}
          </h3>
          <p class="text-af-atone mb-6">
            {{ t('amis.mes_recherches.vide_texte') }}
          </p>
          <NuxtLink
            to="/retrouve-amis/nouveau"
            class="inline-flex items-center gap-2 px-6 py-3 bg-af-chocolat text-white font-semibold rounded-lg hover:opacity-90 transition-colors"
          >
            <font-awesome-icon :icon="['fas', 'plus']" />
            {{ t('amis.hero.creer_avis') }}
          </NuxtLink>
        </div>

        <!-- Grille des avis -->
        <div v-else>
          <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
            <div
              v-for="avis in avisListe"
              :key="avis.id"
              class="bg-af-surface rounded-lg shadow-sm border border-af-bordure overflow-hidden hover:shadow-md transition-shadow"
            >
              <!-- Photo ou placeholder -->
              <div class="h-40 bg-af-fond overflow-hidden">
                <img
                  v-if="avis.photo_url"
                  :src="avis.photo_url"
                  :alt="avis.nom_recherche"
                  class="w-full h-full object-cover"
                >
                <div v-else class="w-full h-full flex flex-col items-center justify-center text-af-atone-2">
                  <font-awesome-icon :icon="['fas', 'user']" class="text-5xl mb-2" />
                  <span class="text-xs text-af-atone-2">{{ t('amis.photo_indisponible') }}</span>
                </div>
              </div>

              <div class="p-5">
                <div class="flex items-start justify-between mb-3">
                  <h3 class="text-lg font-semibold text-af-encre line-clamp-1">
                    {{ avis.nom_recherche }} {{ avis.prenom_recherche }}
                  </h3>
                  <span
                    class="shrink-0 ms-2 px-2.5 py-0.5 text-xs font-medium rounded-full capitalize"
                    :class="badgeCouleur(avis.etat)"
                  >
                    {{ libelleEtat(avis.etat) }}
                  </span>
                </div>

                <!-- Type de relation -->
                <p v-if="avis.type_relation" class="text-sm text-af-atone mb-1">
                  <font-awesome-icon :icon="['fas', 'heart']" class="me-1 text-af-chocolat" />
                  {{ labelRelation(avis.type_relation, avis.type_relation_autre) }}
                </p>

                <!-- Genre -->
                <p v-if="avis.genre_recherche" class="text-sm text-af-atone mb-1">
                  <font-awesome-icon :icon="['fas', 'user']" class="me-1" />
                  {{ avis.genre_recherche === 'homme' ? t('amis.genres.homme') : t('amis.genres.femme') }}
                </p>

                <!-- Lieu -->
                <p v-if="avis.ville_rencontre || avis.localite_rencontre" class="text-sm text-af-atone mb-1">
                  <font-awesome-icon :icon="['fas', 'location-dot']" class="me-1" />
                  {{ avis.localite_rencontre }}{{ avis.localite_rencontre && avis.ville_rencontre ? ', ' : '' }}{{ avis.ville_rencontre }}
                </p>

                <!-- Reseaux sociaux -->
                <p v-if="avis.rencontre_reseaux_sociaux && avis.reseaux_sociaux" class="text-sm text-af-atone mb-1">
                  <font-awesome-icon :icon="['fas', 'share-nodes']" class="me-1" />
                  {{ avis.reseaux_sociaux.split(',').join(', ') }}
                </p>

                <!-- Description -->
                <p v-if="avis.description_physique" class="text-sm text-af-corps line-clamp-2 mt-2 mb-3">
                  {{ avis.description_physique }}
                </p>

                <!-- Lien public -->
                <div v-if="avis.est_public && avis.slug && avis.etat === 'actif'" class="mb-3 p-2.5 bg-af-vert/5 rounded-lg">
                  <NuxtLink
                    :to="`/retrouve-amis/public/${avis.slug}`"
                    class="text-xs text-af-vert hover:opacity-80 hover:underline break-all"
                    target="_blank"
                  >
                    <font-awesome-icon :icon="['fas', 'globe']" class="me-1" />
                    {{ t('amis.mes_recherches.avis_public') }}
                    <font-awesome-icon :icon="['fas', 'arrow-up-right-from-square']" class="ms-1" />
                  </NuxtLink>
                </div>

                <!-- Date -->
                <p class="text-xs text-af-atone-2 mb-3">
                  <font-awesome-icon :icon="['fas', 'clock']" class="me-1" />
                  {{ formaterDate(avis.created_at) }}
                </p>

                <!-- Boutons d'action -->
                <div class="flex items-center gap-1.5 pt-3 border-t border-af-bordure">
                  <button
                    class="flex-1 px-3 py-2 text-xs font-medium text-af-chocolat bg-af-chocolat/5 rounded-lg hover:bg-af-chocolat/10 transition-colors cursor-pointer text-center"
                    :title="t('amis.mes_recherches.voir_avis_public')"
                    @click="onVoir(avis.slug)"
                  >
                    <font-awesome-icon :icon="['fas', 'eye']" class="me-1" />
                    {{ t('commun.actions.voir') }}
                  </button>
                  <button
                    v-if="avis.etat === 'actif'"
                    class="flex-1 px-3 py-2 text-xs font-medium text-af-chocolat bg-af-chocolat/5 rounded-lg hover:bg-af-chocolat/10 transition-colors cursor-pointer text-center"
                    :title="t('amis.mes_recherches.modifier_avis')"
                    @click="onModifier(avis.id)"
                  >
                    <font-awesome-icon :icon="['fas', 'pen']" class="me-1" />
                    {{ t('commun.actions.modifier') }}
                  </button>
                  <button
                    v-if="avis.etat === 'actif'"
                    class="flex-1 px-3 py-2 text-xs font-medium text-af-chocolat bg-af-chocolat/5 rounded-lg hover:bg-af-chocolat/10 transition-colors cursor-pointer text-center"
                    :title="t('amis.mes_recherches.cloturer_avis')"
                    @click="onDemanderCloture(avis.id)"
                  >
                    <font-awesome-icon :icon="['fas', 'circle-xmark']" class="me-1" />
                    {{ t('amis.actions.cloturer') }}
                  </button>
                  <button
                    class="px-2.5 py-2 text-xs font-medium text-af-live bg-af-live/5 rounded-lg hover:bg-af-live/10 transition-colors cursor-pointer"
                    :title="t('amis.mes_recherches.supprimer_definitivement')"
                    @click="onDemanderSuppression(avis.id)"
                  >
                    <font-awesome-icon :icon="['fas', 'trash']" />
                  </button>
                </div>
              </div>
            </div>
          </div>

          <!-- Pagination -->
          <div v-if="totalPages > 1" class="flex items-center justify-center gap-2 mt-10">
            <button
              class="px-3 py-2 text-sm font-medium rounded-lg transition-colors cursor-pointer"
              :class="page === 1 ? 'text-af-atone-2 cursor-not-allowed' : 'text-af-corps hover:bg-af-fond'"
              :disabled="page === 1"
              :aria-label="t('commun.actions.precedent')"
              @click="onChangerPage(page - 1)"
            >
              <font-awesome-icon :icon="['fas', 'chevron-left']" />
            </button>
            <template v-for="p in totalPages" :key="p">
              <button
                class="w-10 h-10 text-sm font-medium rounded-lg transition-colors cursor-pointer"
                :class="p === page ? 'bg-af-chocolat text-white' : 'text-af-corps hover:bg-af-fond'"
                @click="onChangerPage(p)"
              >
                {{ p }}
              </button>
            </template>
            <button
              class="px-3 py-2 text-sm font-medium rounded-lg transition-colors cursor-pointer"
              :class="page === totalPages ? 'text-af-atone-2 cursor-not-allowed' : 'text-af-corps hover:bg-af-fond'"
              :disabled="page === totalPages"
              :aria-label="t('commun.actions.suivant')"
              @click="onChangerPage(page + 1)"
            >
              <font-awesome-icon :icon="['fas', 'chevron-right']" />
            </button>
          </div>
        </div>
    </div>

    <AfricansModale
      :model-value="confirmationCloture"
      :titre="t('amis.mes_recherches.confirmer_cloture')"
      icone="fa-solid fa-circle-xmark"
      ton="chocolat"
      @update:model-value="onAnnulerCloture"
    >
      <p class="text-[14px]/[1.6] text-af-corps">
        {{ t('amis.mes_recherches.cloture_texte') }}
      </p>

      <template #actions>
        <button
          type="button"
          class="text-base font-bold text-af-corps transition hover:opacity-70"
          @click="onAnnulerCloture"
        >
          {{ t('commun.actions.annuler') }}
        </button>
        <AfricansBouton icone="fa-solid fa-circle-xmark" @click="onConfirmerCloture">
          {{ t('amis.mes_recherches.oui_cloturer') }}
        </AfricansBouton>
      </template>
    </AfricansModale>

    <AfricansModale
      :model-value="confirmationSuppression"
      :titre="t('amis.mes_recherches.supprimer_titre')"
      icone="fa-solid fa-triangle-exclamation"
      ton="chocolat"
      @update:model-value="onAnnulerSuppression"
    >
      <p class="text-[14px]/[1.6] text-af-corps">
        {{ t('amis.mes_recherches.supprimer_texte') }}
        <strong class="font-bold text-af-live">{{ t('amis.mes_recherches.irreversible') }}</strong>
      </p>

      <template #actions>
        <button
          type="button"
          class="text-base font-bold text-af-corps transition hover:opacity-70"
          @click="onAnnulerSuppression"
        >
          {{ t('commun.actions.annuler') }}
        </button>
        <!-- Bouton brut : la variante destructrice n'existe pas parmi les
             trois variantes d'AfricansBouton, et la couleur porte le sens. -->
        <button
          type="button"
          class="inline-flex h-10 items-center justify-center gap-2 rounded-lg bg-af-live px-6 text-base font-bold text-white transition hover:opacity-90"
          @click="onConfirmerSuppression"
        >
          <font-awesome-icon icon="fa-solid fa-trash" />
          {{ t('amis.mes_recherches.oui_supprimer') }}
        </button>
      </template>
    </AfricansModale>

    <template #rail>
      <RetrouveAmisSideBar />
    </template>
  </NuxtLayout>
</template>
