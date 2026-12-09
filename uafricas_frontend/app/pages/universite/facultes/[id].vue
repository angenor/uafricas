<script setup lang="ts">
import { useFacultes, type Faculte } from '~/composables/useFacultes'

/**
 * Fiche d'une faculté partenaire, portée sur le gabarit de la refonte.
 *
 * Le repli sur les mocks est SUPPRIMÉ. En cas d'échec de l'API, la page
 * affichait une faculté INVENTÉE — programmes, frais de scolarité, effectifs —
 * sans rien signaler au visiteur, et un `console.warn` que personne ne lit.
 * Une panne doit se dire ; elle ne doit pas se combler par de la fiction.
 *
 * L'`alert()` de « manifester son intérêt » laisse place à une modale qui
 * énonce ce qui est : aucun endpoint ne reçoit encore cette manifestation.
 */
definePageMeta({ layout: false })

const route = useRoute()
const { loading, obtenirFaculte } = useFacultes()
const { t } = useI18n()
const { formaterNombre } = useFormatLocale()

const faculte = ref<Faculte | null>(null)
const erreur = ref<string | null>(null)
const interetOuvert = ref(false)

const charger = async () => {
  erreur.value = null
  try {
    faculte.value = await obtenirFaculte(route.params.id as string)
  }
  catch (e: any) {
    faculte.value = null
    erreur.value = e?.message || t('universite.faculte.erreur_chargement')
  }
}

onMounted(charger)

useHead({ title: computed(() => faculte.value ? `${faculte.value.titre} | Muniversa` : t('universite.faculte.meta_titre')) })

const groupesProgrammes = computed(() => {
  const p = faculte.value?.programmesResume
  if (!p) return []
  return [
    { titre: t('universite.faculte.programmes.licences'), items: p.licence },
    { titre: t('universite.faculte.programmes.masters'), items: p.master },
    { titre: t('universite.faculte.programmes.doctorats'), items: p.doctorat },
    { titre: t('universite.faculte.programmes.certificats'), items: p.certificats },
  ].filter(g => g.items?.length)
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <AfricansBandeauModule
        :titre="faculte?.titre ?? t('universite.faculte.libelle')"
        :sous-titre="faculte?.acronyme"
        :image="faculte?.imageCouverture || '/images/education.png'"
      >
        <template v-if="faculte?.accepteNouveauxInscrits" #action>
          <span class="rounded-lg bg-af-vert px-4 py-2 text-[14px]/[1.4] font-bold text-white">
            {{ t('universite.formation.statuts.inscriptions_ouvertes') }}
          </span>
        </template>
      </AfricansBandeauModule>
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Muniversa', vers: '/universite' },
          { libelle: t('universite.accueil.sections.facultes_titre'), vers: '/universite/facultes' },
          { libelle: faculte?.titre ?? t('universite.faculte.libelle') },
        ]"
      />
    </template>

    <div v-if="loading" class="flex flex-col gap-6">
      <div v-for="n in 2" :key="n" class="h-48 animate-pulse rounded-[10px] bg-af-bordure" />
    </div>

    <!-- Une panne se dit. Elle ne se comble pas par une faculté inventée. -->
    <div v-else-if="!faculte" class="rounded-[10px] border border-af-bordure bg-white p-12 text-center">
      <font-awesome-icon icon="fa-solid fa-building-columns" class="text-4xl text-af-atone-2" />
      <p class="mt-4 text-[16px]/[1.4] font-bold">
        {{ erreur ? t('universite.faculte.non_chargee') : t('universite.faculte.introuvable') }}
      </p>
      <p class="mx-auto mt-2 max-w-md text-[14px]/[1.4] text-af-corps">
        {{ erreur ?? t('universite.faculte.introuvable_texte') }}
      </p>
      <div class="mt-6 flex flex-wrap justify-center gap-3">
        <AfricansBouton v-if="erreur" icone="fa-solid fa-rotate-right" @click="charger">{{ t('commun.actions.reessayer') }}</AfricansBouton>
        <AfricansBouton variante="secondaire" icone="fa-solid fa-arrow-left" vers="/universite/facultes">
          {{ t('universite.faculte.retour') }}
        </AfricansBouton>
      </div>
    </div>

    <div v-else class="flex flex-col gap-6">
      <AfricansAccordeon :titre="t('universite.faculte.a_propos')" icone="fa-solid fa-circle-info" par-defaut-ouvert>
        <p class="text-[14px]/[1.6] whitespace-pre-line text-af-corps">{{ faculte.description }}</p>
      </AfricansAccordeon>

      <AfricansAccordeon v-if="groupesProgrammes.length" :titre="t('universite.faculte.programmes_proposes')" icone="fa-solid fa-graduation-cap" par-defaut-ouvert>
        <div class="grid gap-5 sm:grid-cols-2">
          <div v-for="groupe in groupesProgrammes" :key="groupe.titre">
            <h3 class="mb-2 text-[14px]/[1.4] font-bold text-af-chocolat">{{ groupe.titre }}</h3>
            <ul class="flex flex-col gap-1">
              <li v-for="prog in groupe.items" :key="prog" class="flex gap-2 text-[14px]/[1.5] text-af-corps">
                <font-awesome-icon icon="fa-solid fa-circle" class="mt-2 size-1.5 shrink-0 text-af-atone-2" />
                {{ prog }}
              </li>
            </ul>
          </div>
        </div>
      </AfricansAccordeon>

      <AfricansAccordeon v-if="faculte.pointsForts?.length" :titre="t('universite.faculte.points_forts')" icone="fa-solid fa-star">
        <ul class="flex flex-col gap-2">
          <li v-for="point in faculte.pointsForts" :key="point" class="flex gap-3 text-[14px]/[1.5] text-af-corps">
            <font-awesome-icon icon="fa-solid fa-circle-check" class="mt-1 size-4 shrink-0 text-af-vert" />
            {{ point }}
          </li>
        </ul>
      </AfricansAccordeon>

      <AfricansAccordeon v-if="faculte.domainesEtudes?.length" :titre="t('universite.faculte.domaines')" icone="fa-solid fa-book">
        <div class="flex flex-wrap gap-2">
          <AfricansEtiquette v-for="d in faculte.domainesEtudes" :key="d">{{ d }}</AfricansEtiquette>
        </div>
      </AfricansAccordeon>
    </div>

    <template #rail>
      <template v-if="faculte">
        <AfricansPanneau v-if="faculte.ecolePartenaire" :titre="t('universite.faculte.ecole_partenaire')" icone="fa-solid fa-building-columns">
          <p class="text-[14px]/[1.4] font-bold text-af-encre">{{ faculte.ecolePartenaire.nom }}</p>
          <p class="mt-1 text-[14px]/[1.4] text-af-corps">
            {{ faculte.ecolePartenaire.ville }}, {{ faculte.ecolePartenaire.pays }}
          </p>
          <AfricansEtiquette class="mt-3" :ton="faculte.ecolePartenaire.type === 'publique' ? 'vert' : 'gris'">
            {{ faculte.ecolePartenaire.type === 'publique' ? t('universite.facultes.public') : t('universite.facultes.prive') }}
          </AfricansEtiquette>
          <a
            v-if="faculte.ecolePartenaire.siteWeb"
            :href="faculte.ecolePartenaire.siteWeb"
            target="_blank"
            rel="noopener noreferrer"
            class="mt-4 flex items-center gap-2 text-[14px]/[1.4] font-bold text-af-chocolat transition hover:opacity-70"
          >
            <font-awesome-icon icon="fa-solid fa-link" />
            {{ t('universite.faculte.site') }}
          </a>
        </AfricansPanneau>

        <AfricansPanneau :titre="t('universite.faculte.conditions')" icone="fa-solid fa-clipboard-list">
          <dl class="flex flex-col gap-3">
            <div v-if="faculte.conditionsAdmission?.diplomeMinimum">
              <dt class="text-[12px]/[1.4] text-af-atone">{{ t('universite.faculte.diplome_minimum') }}</dt>
              <dd class="text-[14px]/[1.4] font-bold">{{ faculte.conditionsAdmission.diplomeMinimum }}</dd>
            </div>
            <div v-if="faculte.conditionsAdmission?.languesEnseignement?.length">
              <dt class="text-[12px]/[1.4] text-af-atone">{{ t('universite.faculte.langues_enseignement') }}</dt>
              <dd class="text-[14px]/[1.4] font-bold">{{ faculte.conditionsAdmission.languesEnseignement.join(', ') }}</dd>
            </div>
            <div v-if="faculte.conditionsAdmission?.fraisScolariteAnnuels?.max">
              <dt class="text-[12px]/[1.4] text-af-atone">{{ t('universite.faculte.frais_annuels') }}</dt>
              <dd class="text-[14px]/[1.4] font-bold">
                {{ t('universite.faculte.frais_fourchette', { min: formaterNombre(faculte.conditionsAdmission.fraisScolariteAnnuels.min), max: formaterNombre(faculte.conditionsAdmission.fraisScolariteAnnuels.max) }) }}
              </dd>
              <dd v-if="faculte.conditionsAdmission.fraisScolariteAnnuels.boursesPossibles" class="text-[12px]/[1.4] text-af-vert">
                {{ t('universite.faculte.bourses') }}
              </dd>
            </div>
            <div v-if="faculte.conditionsAdmission?.periodesInscription">
              <dt class="text-[12px]/[1.4] text-af-atone">{{ t('universite.faculte.periodes') }}</dt>
              <dd class="text-[14px]/[1.4] font-bold">{{ faculte.conditionsAdmission.periodesInscription }}</dd>
            </div>
          </dl>
        </AfricansPanneau>

        <AfricansPanneau :titre="t('universite.faculte.effectifs')" icone="fa-solid fa-users">
          <dl class="flex flex-col">
            <div class="flex items-baseline justify-between gap-4 pb-3">
              <dt class="text-[14px]/[1.4] font-bold">{{ t('universite.faculte.inscrits_total') }}</dt>
              <dd class="text-[14px]/[1.4] font-bold text-af-chocolat">{{ faculte.stats?.nombreInscritsTotal ?? 0 }}</dd>
            </div>
            <div class="flex items-baseline justify-between gap-4 border-t border-af-bordure pt-3">
              <dt class="text-[14px]/[1.4] font-bold">{{ t('universite.faculte.cette_annee') }}</dt>
              <dd class="text-[14px]/[1.4] font-bold text-af-chocolat">{{ faculte.stats?.nombreInscritsAnneeEnCours ?? 0 }}</dd>
            </div>
          </dl>
        </AfricansPanneau>

        <AfricansPanneau :titre="t('universite.faculte.candidater')" icone="fa-solid fa-paper-plane">
          <AfricansBouton
            pleine-largeur
            icone="fa-solid fa-paper-plane"
            :desactive="!faculte.accepteNouveauxInscrits"
            @click="interetOuvert = true"
          >
            {{ faculte.accepteNouveauxInscrits ? t('universite.faculte.manifester_interet') : t('universite.facultes.inscriptions_fermees') }}
          </AfricansBouton>
        </AfricansPanneau>
      </template>
    </template>

    <AfricansModale
      v-model="interetOuvert"
:titre="t('universite.faculte.manifester_interet')"
      icone="fa-solid fa-paper-plane"
    >
      <i18n-t scope="global" v-if="faculte" keypath="universite.facultes.interet_pour" tag="p" class="text-[14px]/[1.5] text-af-corps">
        <template #titre><strong class="font-bold text-af-encre">{{ faculte.titre }}</strong></template>
      </i18n-t>
      <!-- Dit ce qui est : aucun endpoint ne reçoit encore cette manifestation.
           Un `alert()` disait la même chose, mais sans laisser de porte de sortie. -->
      <p class="mt-3 text-[14px]/[1.4] text-af-atone">
        {{ t('universite.facultes.candidature_fermee') }}
      </p>

      <template #actions>
        <AfricansBouton @click="interetOuvert = false">{{ t('universite.presentation.compris') }}</AfricansBouton>
      </template>
    </AfricansModale>
  </NuxtLayout>
</template>
