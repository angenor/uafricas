<script setup lang="ts">
/**
 * Coffre-fort familial (demande d'Issa du 2026-12-03) : une famille numérise ses
 * documents sans les publier. Liste des coffres dont je suis membre, création.
 */
import { useCoffre, messageErreurCoffre, tailleLisible, LIBELLES_ROLE, type CoffreResume } from '~/composables/useCoffre'

definePageMeta({ middleware: 'auth', layout: false })
useHead({ title: 'Coffre familial | Codimoi | AfricanS' })

const { mesCoffres, creerCoffre } = useCoffre()
const coffres = ref<CoffreResume[]>([])
const actif = ref(true)
const chargement = ref(true)
const erreur = ref<string | null>(null)

const creation = ref(false)
const nom = ref('')
const description = ref('')
const envoi = ref(false)

const charger = async () => {
  chargement.value = true
  try {
    const r = await mesCoffres()
    coffres.value = r.coffres
    actif.value = r.actif
  }
  catch (e) {
    erreur.value = messageErreurCoffre(e)
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)

const creer = async () => {
  if (!nom.value.trim()) return
  envoi.value = true
  erreur.value = null
  try {
    const { id } = await creerCoffre(nom.value, description.value)
    await navigateTo(`/codi-moi/coffre/${id}`)
  }
  catch (e) {
    erreur.value = messageErreurCoffre(e)
  }
  finally {
    envoi.value = false
  }
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Codimoi', vers: '/codi-moi' }, { libelle: 'Coffre familial' }]">
        <template v-if="actif" #action>
          <AfricansBouton icone="fa-solid fa-vault" @click="creation = true">Nouveau coffre</AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-8">
      <header class="max-w-prose">
        <h1 class="text-[32px]/[1.15] text-af-encre">Coffre familial</h1>
        <p class="mt-3 text-[16px]/[1.5] text-af-corps">
          Numérisez le livre de famille, les actes, les photos anciennes, sans les publier.
          Vous choisissez les proches qui les voient ; personne d’autre n’y a accès.
        </p>
      </header>

      <p v-if="erreur" role="alert" class="text-[14px]/[1.4] text-af-faux">{{ erreur }}</p>
      <p v-if="!actif && !chargement" role="status" class="rounded border border-af-bordure bg-af-surface p-4 text-[14px]/[1.5] text-af-corps">
        Le coffre-fort n’est pas encore ouvert sur ce serveur. Revenez bientôt.
      </p>

      <div v-if="chargement" class="h-40 animate-pulse rounded-lg bg-af-bordure" />

      <div v-else-if="!coffres.length && actif" class="rounded-lg border border-af-bordure bg-af-surface p-10 text-center">
        <font-awesome-icon icon="fa-solid fa-vault" class="size-8 text-af-chocolat" />
        <p class="mt-4 text-[16px]/[1.4] font-semibold text-af-encre">Aucun coffre pour l’instant</p>
        <p class="mx-auto mt-2 max-w-prose text-[14px]/[1.5] text-af-corps">
          Créez le coffre de votre famille, déposez-y vos documents, puis invitez les proches qui doivent les voir.
        </p>
        <AfricansBouton class="mt-6" icone="fa-solid fa-vault" @click="creation = true">Créer un coffre</AfricansBouton>
      </div>

      <ul v-else class="grid gap-4 sm:grid-cols-2">
        <li v-for="c in coffres" :key="c.id">
          <NuxtLink :to="`/codi-moi/coffre/${c.id}`" class="flex h-full flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-5 hover:border-af-chocolat">
            <div class="flex items-start gap-3">
              <span class="grid size-10 shrink-0 place-items-center rounded-full bg-af-fond text-af-chocolat">
                <font-awesome-icon icon="fa-solid fa-vault" class="size-4" />
              </span>
              <div class="min-w-0">
                <h2 class="text-[19px]/[1.3] text-af-encre">{{ c.nom }}</h2>
                <p class="text-[13px]/[1.4] text-af-atone">
                  {{ LIBELLES_ROLE[c.role] }}<template v-if="c.role !== 'proprietaire'"> · coffre de {{ c.proprietaire_nom }}</template>
                </p>
              </div>
            </div>
            <p v-if="c.description" class="line-clamp-2 text-[14px]/[1.5] text-af-corps">{{ c.description }}</p>
            <p class="mt-auto text-[13px]/[1.4] text-af-atone tabular-nums">
              {{ c.nombre_documents }} document{{ c.nombre_documents > 1 ? 's' : '' }} · {{ tailleLisible(c.octets_utilises) }} ·
              {{ c.nombre_membres }} membre{{ c.nombre_membres > 1 ? 's' : '' }}
            </p>
          </NuxtLink>
        </li>
      </ul>
    </div>

    <template #rail>
      <CoffreProtection />
    </template>

    <AfricansModale v-model="creation" titre="Nouveau coffre" sous-titre="Vous en serez le propriétaire" icone="fa-solid fa-vault">
      <form class="flex flex-col gap-5" @submit.prevent="creer">
        <AfricansChamp v-model="nom" libelle="Nom du coffre" placeholder="Archives de la famille Konaté" :maxlength="120" obligatoire />
        <AfricansChamp v-model="description" type="textarea" libelle="Description" placeholder="Ce que la famille y range" :maxlength="1000" :lignes="3" />
      </form>
      <template #actions>
        <AfricansBouton variante="secondaire" @click="creation = false">Annuler</AfricansBouton>
        <AfricansBouton :desactive="envoi || !nom.trim()" :tourne="envoi" icone="fa-solid fa-vault" @click="creer">Créer</AfricansBouton>
      </template>
    </AfricansModale>
  </NuxtLayout>
</template>
