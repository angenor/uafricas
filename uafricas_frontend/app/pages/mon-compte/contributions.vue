<script setup lang="ts">
import { useUserStore } from '~/stores/user'

/**
 * Mes contributions : portée sur le gabarit de la refonte.
 *
 * La page était restée sur l'ancienne enveloppe (barre à méga-menus, pas de
 * navigation latérale). Trois autres défauts sont corrigés au passage :
 *
 *   - `recette_culinaire` s'affichait BRUT, l'enum n'ayant jamais été ajouté à
 *     la table de libellés : de même pour `modification`, que le SQL emploie
 *     alors que la table ne connaissait que `edition` ;
 *   - toutes les lignes d'un même territoire se ressemblaient : « Côte d'Ivoire ·
 *     Personnalité connue · Modification », cinq fois, sans moyen de les
 *     distinguer. L'API renvoie désormais `libelle_objet`, tiré du payload ;
 *   - les filtres occupaient une barre pleine largeur au-dessus de la liste ;
 *     ils passent dans le rail, avec le décompte par état.
 */
definePageMeta({ middleware: 'auth', layout: false })

const { t } = useI18n()
const { formaterDate } = useFormatLocale()

useHead({ title: () => t('compte.contributions.titre_page') })

interface MaContribution {
  id: string
  fiche_pays_id: string
  pays_nom: string | null
  type_objet_contribution: string
  section_afripulse: string | null
  type_contribution: string
  etat: string
  note_moderation: string | null
  libelle_objet: string | null
  created_at: string
  traite_at: string | null
}

interface ReponseAPI {
  success: boolean
  data: { contributions: MaContribution[], total: number } | null
  error: string | null
}

const config = useRuntimeConfig()
const apiBase = config.public.apiBaseUrl as string
const userStore = useUserStore()

const contributions = ref<MaContribution[]>([])
const chargement = ref(false)
const total = ref(0)
const page = ref(1)
const parPage = ref(20)

const filtres = reactive({ etat: '', type_objet: '' })

const totalPages = computed(() => Math.max(1, Math.ceil(total.value / parPage.value)))
const filtreActif = computed(() => Boolean(filtres.etat || filtres.type_objet))

const charger = async () => {
  chargement.value = true
  try {
    const params = new URLSearchParams({
      page: String(page.value),
      par_page: String(parPage.value),
    })
    if (filtres.etat) params.set('etat', filtres.etat)
    if (filtres.type_objet) params.set('type_objet', filtres.type_objet)

    const reponse = await $fetch<ReponseAPI>(
      `${apiBase}/api/fiches-pays/moi/contributions?${params}`,
      { headers: { Authorization: `Bearer ${userStore.accessToken}` } },
    )
    if (reponse.success && reponse.data) {
      contributions.value = reponse.data.contributions
      total.value = reponse.data.total
    }
  }
  catch (e) {
    console.error('Erreur chargement contributions:', e)
  }
  finally {
    chargement.value = false
  }
}

const rafraichir = () => {
  page.value = 1
  charger()
}

const reinitialiser = () => {
  filtres.etat = ''
  filtres.type_objet = ''
  rafraichir()
}

const allerPage = (n: number) => {
  if (n < 1 || n > totalPages.value) return
  page.value = n
  charger()
}

onMounted(charger)

// ─── Libellés ─────────────────────────────────────────────────────────────

const ETATS = [
  { valeur: 'en_attente', cle: 'commun.etats.en_attente', icone: 'fa-solid fa-clock', ton: 'bg-af-chocolat/10 text-af-chocolat' },
  { valeur: 'approuvee', cle: 'compte.contributions.etats.approuvee', icone: 'fa-solid fa-circle-check', ton: 'bg-af-vert/10 text-af-vert' },
  { valeur: 'refusee', cle: 'compte.contributions.etats.refusee', icone: 'fa-solid fa-circle-xmark', ton: 'bg-af-live/10 text-af-live' },
  { valeur: 'rejetee', cle: 'compte.contributions.etats.refusee', icone: 'fa-solid fa-circle-xmark', ton: 'bg-af-live/10 text-af-live' },
  { valeur: 'obsolete', cle: 'compte.contributions.etats.obsolete', icone: 'fa-solid fa-ban', ton: 'bg-af-fond text-af-atone' }]
/** La constante porte la CLÉ ; le libellé est traduit ici, à l'affichage. */
const etat = (e: string) => {
  const trouve = ETATS.find(x => x.valeur === e)
  return trouve
    ? { valeur: trouve.valeur, libelle: t(trouve.cle), icone: trouve.icone, ton: trouve.ton }
    : { valeur: e, libelle: e, icone: 'fa-solid fa-circle', ton: 'bg-af-fond text-af-corps' }
}

/** Les huit `type_objet_contribution` de l'enum SQL, aucun ne doit tomber
 *  en repli sur sa valeur brute, comme le faisait `recette_culinaire`.
 *  Valeur = clé de traduction sous `compte.contributions.types_objet`. */
const TYPES_OBJET: Record<string, string> = {
  fiche_pays: 'compte.contributions.types_objet.fiche_pays',
  site_touristique: 'compte.contributions.types_objet.site_touristique',
  secteur_developpement: 'compte.contributions.types_objet.secteur_developpement',
  personnalite_connue: 'compte.contributions.types_objet.personnalite_connue',
  savoir_pratique: 'compte.contributions.types_objet.savoir_pratique',
  recommandation_visiteur: 'compte.contributions.types_objet.recommandation_visiteur',
  photo_visiteur: 'compte.contributions.types_objet.photo_visiteur',
  recette_culinaire: 'compte.contributions.types_objet.recette_culinaire',
}
const libelleTypeObjet = (type: string) => (TYPES_OBJET[type] ? t(TYPES_OBJET[type]) : type)

/** L'enum SQL dit « modification » ; le code interne disait « edition ». Les
 *  deux graphies circulent, les deux sont traduites. */
const TYPES_CONTRIBUTION: Record<string, string> = {
  ajout: 'compte.contributions.types_contribution.ajout',
  edition: 'compte.contributions.types_contribution.modification',
  modification: 'compte.contributions.types_contribution.modification',
  suppression: 'compte.contributions.types_contribution.suppression',
}
const libelleTypeContribution = (type: string) => (TYPES_CONTRIBUTION[type] ? t(TYPES_CONTRIBUTION[type]) : type)
</script>

<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <AfricansBandeauModule
        :titre="t('compte.contributions.titre')"
        :sous-titre="t('compte.contributions.sous_titre')"
        image="/images/africans/heros/hero-afripulse.jpg"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: t('compte.fil.mon_compte'), vers: '/mon-compte/profil' }, { libelle: t('compte.contributions.titre') }]"
      >
        <template #action>
          <AfricansBouton icone="fa-solid fa-earth-africa" vers="/opportunite-afrique">
            {{ t('compte.contributions.voir_territoires') }}
          </AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-5">
      <MarcheAzmMesContributions />
      <p v-if="!chargement" class="text-[14px]/[1.4] text-af-atone">
        <i18n-t scope="global" :keypath="filtreActif ? 'compte.contributions.decompte_filtre' : 'compte.contributions.decompte'" :plural="total" tag="span">
          <template #n><span class="font-bold text-af-encre">{{ total }}</span></template>
        </i18n-t>
      </p>

      <div v-if="chargement" class="flex flex-col gap-4">
        <div v-for="n in 4" :key="n" class="h-24 animate-pulse rounded-lg bg-af-bordure" />
      </div>

      <div v-else-if="!contributions.length" class="rounded-lg border border-af-bordure bg-af-surface p-12 text-center">
        <font-awesome-icon icon="fa-solid fa-clipboard-list" class="text-4xl text-af-atone-2" />
        <p class="mt-4 text-[16px]/[1.4] font-bold">
          {{ filtreActif ? t('compte.contributions.vide_filtre') : t('compte.contributions.vide') }}
        </p>
        <p class="mt-2 text-[14px]/[1.4] text-af-corps">
          {{ t('compte.contributions.vide_aide') }}
        </p>
        <AfricansBouton class="mt-6" icone="fa-solid fa-earth-africa" vers="/opportunite-afrique">
          {{ t('compte.contributions.decouvrir_territoires') }}
        </AfricansBouton>
      </div>

      <template v-else>
        <article
          v-for="c in contributions"
          :key="c.id"
          class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-5 transition hover:border-af-chocolat"
        >
          <div class="flex flex-wrap items-start justify-between gap-3">
            <div class="flex min-w-0 flex-col gap-2">
              <!-- Le libellé de l'objet AVANT le territoire : c'est lui qui
                   distingue deux lignes d'une même fiche. -->
              <p class="text-[17px]/[1.4] font-bold text-af-encre">
                {{ c.libelle_objet || libelleTypeObjet(c.type_objet_contribution) }}
              </p>
              <p class="flex flex-wrap items-center gap-x-3 gap-y-1 text-[12px]/[1.4] text-af-atone">
                <span
                  class="inline-flex items-center gap-1.5 rounded-full px-2.5 py-0.5 font-bold"
                  :class="etat(c.etat).ton"
                >
                  <font-awesome-icon :icon="etat(c.etat).icone" />
                  {{ etat(c.etat).libelle }}
                </span>
                <span>{{ libelleTypeObjet(c.type_objet_contribution) }}</span>
                <span>·</span>
                <span>{{ libelleTypeContribution(c.type_contribution) }}</span>
                <NuxtLink
                  v-if="c.pays_nom"
                  :to="`/opportunite-afrique/${c.fiche_pays_id}`"
                  class="flex items-center gap-1.5 font-bold text-af-chocolat transition hover:opacity-70"
                >
                  <font-awesome-icon icon="fa-solid fa-location-dot" />
                  {{ c.pays_nom }}
                </NuxtLink>
                <span v-else>{{ t('compte.contributions.types_objet.fiche_pays') }}</span>
              </p>
            </div>

            <p class="shrink-0 text-end text-[12px]/[1.4] text-af-atone">
              {{ t('compte.contributions.soumise_le', { date: formaterDate(c.created_at) }) }}
              <span v-if="c.traite_at" class="block">{{ t('compte.contributions.traitee_le', { date: formaterDate(c.traite_at) }) }}</span>
            </p>
          </div>

          <p
            v-if="c.note_moderation"
            class="rounded-lg border border-af-live/30 bg-af-live/5 p-3 text-[12px]/[1.4] text-af-live"
          >
            <span class="font-bold">{{ t('compte.contributions.motif') }}</span> {{ c.note_moderation }}
          </p>
        </article>

        <nav v-if="totalPages > 1" class="flex items-center justify-center gap-3">
          <AfricansBouton variante="secondaire" :desactive="page <= 1" @click="allerPage(page - 1)">
            {{ t('commun.actions.precedent') }}
          </AfricansBouton>
          <span class="text-[14px]/[1.4] text-af-corps">{{ page }} / {{ totalPages }}</span>
          <AfricansBouton variante="secondaire" :desactive="page >= totalPages" @click="allerPage(page + 1)">
            {{ t('commun.actions.suivant') }}
          </AfricansBouton>
        </nav>
      </template>
    </div>

    <template #rail>
      <AfricansPanneau :titre="t('compte.contributions.filtres')" icone="fa-solid fa-sliders" :action-libelle="t('commun.actions.reinitialiser')" @action="reinitialiser">
        <div class="flex flex-col gap-5">
          <label class="flex flex-col gap-2">
            <span class="text-[12px]/[1.4] font-bold text-af-atone uppercase">{{ t('compte.contributions.etat') }}</span>
            <select
              v-model="filtres.etat"
              class="h-10 w-full rounded-lg border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:outline-2 focus:outline-af-chocolat"
              @change="rafraichir"
            >
              <option value="">{{ t('compte.contributions.tous_etats') }}</option>
              <option value="en_attente">{{ t('commun.etats.en_attente') }}</option>
              <option value="approuvee">{{ t('compte.contributions.etats.approuvee') }}</option>
              <option value="refusee">{{ t('compte.contributions.etats.refusee') }}</option>
              <option value="obsolete">{{ t('compte.contributions.etats.obsolete_retiree') }}</option>
            </select>
          </label>

          <label class="flex flex-col gap-2">
            <span class="text-[12px]/[1.4] font-bold text-af-atone uppercase">{{ t('compte.contributions.type') }}</span>
            <select
              v-model="filtres.type_objet"
              class="h-10 w-full rounded-lg border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:outline-2 focus:outline-af-chocolat"
              @change="rafraichir"
            >
              <option value="">{{ t('compte.contributions.tous_types') }}</option>
              <option v-for="(cleTraduction, cle) in TYPES_OBJET" :key="cle" :value="cle">{{ t(cleTraduction) }}</option>
            </select>
          </label>
        </div>
      </AfricansPanneau>

      <AfricansPanneau titre="Librafrica" icone="fa-solid fa-book">
        <p>{{ t('librafrica.contributions.depuis_compte') }}</p>
        <NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'contributions' } }" class="mt-2 inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4">{{ t('librafrica.contributions.titre') }}</NuxtLink>
      </AfricansPanneau>

      <AfricansPanneau :titre="t('compte.contributions.comment_titre')" icone="fa-solid fa-circle-info">
        <i18n-t scope="global" keypath="compte.contributions.comment_texte" tag="p" class="text-[14px]/[1.4] text-af-corps">
          <template #obsolete><strong class="font-bold text-af-encre">{{ t('compte.contributions.comment_obsolete') }}</strong></template>
        </i18n-t>
      </AfricansPanneau>

      <ComptePanneauNavigation />
    </template>
  </NuxtLayout>
</template>
