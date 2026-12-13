<script setup lang="ts">
/**
 * « C'est mon organisation » sous une fiche publique de l'annuaire
 * (migration 67). Le membre dit sa fonction et comment vérifier son lien ;
 * un référent du pays ou l'équipe tranche, et la fiche lui est confiée.
 */
import { useZlecaf, messageErreurZlecaf, type ActeurAPI } from '~/composables/useZlecaf'

const props = defineProps<{ acteur: ActeurAPI }>()

const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { revendiquer } = useZlecaf()

const ouverte = ref(false)
const envoyee = ref(false)
const envoi = ref(false)
const erreur = ref<string | null>(null)
const fonction = ref('')
const message = ref('')

const ouvrir = () => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  erreur.value = null
  ouverte.value = true
}

const envoyer = async () => {
  erreur.value = !fonction.value.trim()
    ? 'Indiquez votre fonction dans l’organisation.'
    : message.value.trim().length < 20
      ? 'Expliquez en 20 caractères au moins comment vérifier votre lien avec l’organisation.'
      : null
  if (erreur.value) return
  envoi.value = true
  try {
    await revendiquer(props.acteur.id, fonction.value.trim(), message.value.trim())
    envoyee.value = true
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
  finally {
    envoi.value = false
  }
}
</script>

<template>
  <div>
    <button
      type="button"
      class="flex items-center gap-1.5 text-[13px]/[1.4] font-semibold text-af-chocolat hover:underline"
      @click="ouvrir"
    >
      <font-awesome-icon icon="fa-solid fa-hand" class="size-3" />
      C’est mon organisation
    </button>

    <AfricansModale v-model="ouverte" titre="C’est mon organisation" :sous-titre="acteur.nom" icone="fa-solid fa-hand">
      <div v-if="envoyee" class="flex flex-col gap-4">
        <p class="text-[14px]/[1.5] text-af-corps">
          Votre demande est envoyée. Un référent du pays, ou l’équipe AfricanS, vérifie votre lien avec
          l’organisation, puis vous confie la fiche : vous pourrez alors la compléter.
        </p>
        <div class="flex justify-end gap-3">
          <AfricansBouton variante="secondaire" @click="ouverte = false">Fermer</AfricansBouton>
          <AfricansBouton vers="/marche-africain/zlecaf/mes-fiches">Suivre ma demande</AfricansBouton>
        </div>
      </div>
      <form v-else class="flex flex-col gap-4" novalidate @submit.prevent="envoyer">
        <p class="text-[14px]/[1.5] text-af-corps">
          Cette fiche a été relevée par l’équipe sur une source publique. Si vous travaillez pour cette
          organisation, demandez à la reprendre : vous la tiendrez à jour vous-même.
        </p>
        <AfricansChamp v-model="fonction" libelle="Votre fonction" placeholder="Responsable export, directeur…" obligatoire :maxlength="120" />
        <AfricansChamp
          v-model="message"
          type="textarea"
          libelle="Comment vérifier votre lien"
          placeholder="Votre adresse e-mail professionnelle, un numéro du standard où vous joindre…"
          obligatoire
          :maxlength="2000"
        />
        <p v-if="erreur" role="alert" class="flex items-center gap-2 text-[14px]/[1.4] text-af-faux">
          <font-awesome-icon icon="fa-solid fa-circle-exclamation" />{{ erreur }}
        </p>
        <div class="flex justify-end gap-3">
          <AfricansBouton variante="secondaire" @click="ouverte = false">Annuler</AfricansBouton>
          <AfricansBouton type="submit" :desactive="envoi" :tourne="envoi" :icone="envoi ? 'fa-solid fa-spinner' : 'fa-solid fa-paper-plane'">
            Envoyer la demande
          </AfricansBouton>
        </div>
      </form>
    </AfricansModale>
  </div>
</template>
