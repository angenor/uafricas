<script setup lang="ts">
/**
 * Inscription, reconstruite sur les éléments de la refonte.
 *
 * La logique est celle d'avant, inchangée : même `useAuth().register`, mêmes
 * deux validations locales (longueur du mot de passe, correspondance des deux
 * saisies), même redirection vers l'écran d'attente de vérification.
 */
definePageMeta({
  layout: 'auth',
})

const { t } = useI18n()

useHead({
  title: () => t('auth.inscription.titre_page'),
})

const router = useRouter()
const { register, loading, error } = useAuth()

const form = reactive({
  nom: '',
  prenom: '',
  email: '',
  mot_de_passe: '',
  confirmation_mot_de_passe: '',
})

/** Longueur minimale exigée par le serveur, répétée ici pour que le refus
 *  arrive avant l'aller-retour réseau, pas à la place de sa vérification. */
const LONGUEUR_MINIMALE = 6

const validationError = ref<string | null>(null)

const displayError = computed(() => validationError.value || error.value)

/**
 * Signalé pendant la frappe, mais seulement une fois la confirmation
 * commencée : le dire dès le premier caractère saisi ferait clignoter une
 * erreur sur une saisie encore en cours.
 */
const motsDePasseDifferents = computed(() =>
  form.confirmation_mot_de_passe.length > 0
  && form.mot_de_passe !== form.confirmation_mot_de_passe)

const handleRegister = async () => {
  validationError.value = null

  if (form.mot_de_passe.length < LONGUEUR_MINIMALE) {
    validationError.value = t('auth.inscription.mdp_trop_court', { n: LONGUEUR_MINIMALE })
    return
  }

  if (form.mot_de_passe !== form.confirmation_mot_de_passe) {
    validationError.value = t('auth.inscription.mdp_differents')
    return
  }

  try {
    const email = await register(form)
    router.push({ path: '/verification-email-envoyee', query: { email } })
  }
  catch (err) {
    console.error('Erreur inscription:', err)
  }
}
</script>

<template>
  <AfricansCadreAuth :titre="t('auth.inscription.titre')" :sous-titre="t('auth.inscription.sous_titre')">
    <form class="flex flex-col gap-5" @submit.prevent="handleRegister">
      <div class="grid gap-5 sm:grid-cols-2">
        <AfricansChamp
          v-model="form.prenom"
          :libelle="t('auth.champs.prenom')"
          icone="fa-solid fa-user"
          :placeholder="t('auth.champs.prenom_placeholder')"
          autocomplete="given-name"
          obligatoire
          :desactive="loading"
        />
        <AfricansChamp
          v-model="form.nom"
          :libelle="t('auth.champs.nom')"
          icone="fa-solid fa-user"
          :placeholder="t('auth.champs.nom_placeholder')"
          autocomplete="family-name"
          obligatoire
          :desactive="loading"
        />
      </div>

      <AfricansChamp
        v-model="form.email"
        :libelle="t('auth.champs.email')"
        type="email"
        icone="fa-solid fa-envelope"
        :placeholder="t('auth.champs.email_placeholder')"
        autocomplete="email"
        :aide="t('auth.inscription.email_aide')"
        obligatoire
        :desactive="loading"
      />

      <AfricansChamp
        v-model="form.mot_de_passe"
        :libelle="t('auth.champs.mot_de_passe')"
        type="password"
        icone="fa-solid fa-lock"
        :placeholder="t('auth.inscription.mdp_placeholder', { n: LONGUEUR_MINIMALE })"
        autocomplete="new-password"
        obligatoire
        revelable
        :desactive="loading"
      />

      <AfricansChamp
        v-model="form.confirmation_mot_de_passe"
        :libelle="t('auth.inscription.confirmer_mdp')"
        type="password"
        icone="fa-solid fa-lock"
        :placeholder="t('auth.inscription.confirmer_mdp_placeholder')"
        autocomplete="new-password"
        obligatoire
        revelable
        :desactive="loading"
      />

      <!-- Dit pendant la frappe plutôt qu'à la soumission : découvrir au bout
           du formulaire que les deux saisies divergent oblige à les refaire
           toutes les deux, un gestionnaire de mots de passe ne les remplissant
           pas deux fois. -->
      <p
        v-if="motsDePasseDifferents"
        class="-mt-2 flex items-center gap-2 text-[12px]/[1.4] text-af-live"
      >
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
        {{ t('auth.inscription.mdp_differents_aide') }}
      </p>

      <div
        v-if="displayError"
        role="alert"
        class="flex items-start gap-3 rounded-lg border border-af-live/30 bg-af-live/[0.05] px-4 py-3 text-[14px]/[1.4] text-af-corps"
      >
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" class="mt-1 shrink-0 text-af-live" />
        {{ displayError }}
      </div>

      <AfricansBouton
        type="submit"
        pleine-largeur
        :desactive="loading"
        :tourne="loading"
        :icone="loading ? 'fa-solid fa-spinner' : undefined"
      >
        {{ loading ? t('auth.inscription.en_cours') : t('auth.inscription.creer') }}
      </AfricansBouton>
    </form>

    <p class="text-center text-[14px]/[1.4] text-af-corps">
      {{ t('auth.inscription.deja_compte') }}
      <NuxtLink to="/login" class="font-bold text-af-chocolat hover:opacity-70">
        {{ t('commun.actions.se_connecter') }}
      </NuxtLink>
    </p>
  </AfricansCadreAuth>
</template>
