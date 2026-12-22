<template>
  <div
    v-if="etat === 'envoye'"
    ref="confirmation"
    tabindex="-1"
    role="status"
    class="rounded-lg border border-af-vert bg-af-surface p-5 focus:outline-none"
  >
    <p class="flex items-center gap-2 text-[16px]/[1.4] font-bold text-af-encre">
      <font-awesome-icon icon="fa-solid fa-circle-check" class="shrink-0 text-af-vert" />
      {{ t('apropos.contact.succes_titre') }}
    </p>
    <p class="mt-2 text-[14px]/[1.5] break-words text-af-corps">
      {{ t('apropos.contact.succes_texte', { email: formulaire.email }) }}
    </p>
    <button type="button" class="mt-3 text-start text-[14px]/[1.4] font-semibold text-af-chocolat hover:underline" @click="etat = 'saisie'">
      {{ t('apropos.contact.nouveau_message') }}
    </button>
  </div>

  <!-- Variante de la fenêtre « À propos » (maquette du fil v2) : champs sable, bouton pleine largeur. -->
  <form v-else-if="carnet" class="relative grid gap-2.5" @submit.prevent="envoyer">
    <div class="grid gap-2.5 sm:grid-cols-2">
      <label :class="LIBELLE">{{ t('apropos.contact.nom_complet') }}<input v-model="formulaire.nom" :class="CHAMP" required autocomplete="name" maxlength="120" :disabled="enCours" :placeholder="t('auth.champs.nom_placeholder')"></label>
      <label :class="LIBELLE">{{ t('auth.champs.email') }}<input v-model="formulaire.email" :class="CHAMP" type="email" required autocomplete="email" maxlength="254" :disabled="enCours" :placeholder="t('auth.champs.email_placeholder')"></label>
    </div>
    <label :class="LIBELLE">{{ t('apropos.contact.sujet') }}<input v-model="formulaire.sujet" :class="CHAMP" required maxlength="150" :disabled="enCours" :placeholder="t('apropos.contact.sujet_placeholder')"></label>
    <label :class="LIBELLE">{{ t('apropos.contact.message') }}<textarea v-model="formulaire.message" :class="CHAMP" required rows="4" maxlength="5000" :disabled="enCours" :placeholder="t('apropos.contact.message_placeholder')" /></label>
    <div class="absolute size-px overflow-hidden opacity-0" aria-hidden="true">
      <input v-model="formulaire.site_web" type="text" name="site_web" tabindex="-1" autocomplete="off">
    </div>
    <p v-if="erreur" role="alert" class="text-[14px]/[1.5] text-af-faux">{{ t(erreur, { email: EMAIL_EQUIPE }) }}</p>
    <button type="submit" class="mt-1 min-h-[46px] rounded bg-af-chocolat px-4 text-[16px] font-bold text-af-surface transition-colors duration-150 hover:bg-af-tampon disabled:opacity-60" :disabled="enCours">
      {{ enCours ? t('apropos.contact.envoi_en_cours') : t('apropos.contact.envoyer') }}
    </button>
  </form>

  <form v-else class="@container relative flex flex-col gap-4" @submit.prevent="envoyer">
    <div class="grid gap-4 @md:grid-cols-2">
      <AfricansChamp
        v-model="formulaire.nom"
        :libelle="t('apropos.contact.nom_complet')"
        :placeholder="t('auth.champs.nom_placeholder')"
        autocomplete="name"
        :maxlength="120"
        :desactive="enCours"
        obligatoire
      />
      <AfricansChamp
        v-model="formulaire.email"
        type="email"
        :libelle="t('auth.champs.email')"
        :placeholder="t('auth.champs.email_placeholder')"
        autocomplete="email"
        :maxlength="254"
        :desactive="enCours"
        obligatoire
      />
    </div>
    <AfricansChamp
      v-model="formulaire.sujet"
      :libelle="t('apropos.contact.sujet')"
      :placeholder="t('apropos.contact.sujet_placeholder')"
      :maxlength="150"
      :desactive="enCours"
      obligatoire
    />
    <AfricansChamp
      v-model="formulaire.message"
      type="textarea"
      :lignes="5"
      :libelle="t('apropos.contact.message')"
      :placeholder="t('apropos.contact.message_placeholder')"
      :maxlength="5000"
      :desactive="enCours"
      obligatoire
    />

    <!-- Champ piège : hors écran et hors tabulation, seul un robot le remplit. -->
    <div class="absolute size-px overflow-hidden opacity-0" aria-hidden="true">
      <input v-model="formulaire.site_web" type="text" name="site_web" tabindex="-1" autocomplete="off">
    </div>

    <p v-if="erreur" role="alert" class="flex items-start gap-2 text-[14px]/[1.5] text-af-faux">
      <font-awesome-icon icon="fa-solid fa-circle-exclamation" class="mt-1 shrink-0" />
      <span class="min-w-0 break-words">{{ t(erreur, { email: EMAIL_EQUIPE }) }}</span>
    </p>

    <AfricansBouton
      type="submit"
      class="h-auto! min-h-10 py-2 @md:self-start"
      :icone="enCours ? 'fa-solid fa-spinner' : 'fa-solid fa-paper-plane'"
      :tourne="enCours"
      :desactive="enCours"
    >
      {{ enCours ? t('apropos.contact.envoi_en_cours') : t('apropos.contact.envoyer') }}
    </AfricansBouton>
  </form>
</template>

<script setup lang="ts">
/**
 * Formulaire de contact, partagé par l'accueil et `/a-propos/contact`.
 * `POST /api/contact` transmet le message par e-mail à l'équipe. Les longueurs
 * maximales sont celles du serveur (`handlers/contact.rs`).
 */
import { useUserStore } from '~/stores/user'

defineProps<{ carnet?: boolean }>()

const EMAIL_EQUIPE = 'uafricas@gmail.com'
const LIBELLE = 'grid gap-1 text-[14px] font-semibold text-af-encre'
const CHAMP = 'w-full resize-y rounded border border-af-bordure bg-af-fond px-3 py-2.5 text-[15px]/[1.4] font-normal text-af-encre placeholder:text-af-atone focus:border-af-chocolat focus:bg-af-surface focus:outline-2 focus:outline-af-chocolat'
const MESSAGE_MIN = 10

const { t } = useI18n()
const apiBase = useRuntimeConfig().public.apiBaseUrl as string
const userStore = useUserStore()

const formulaire = reactive({ nom: '', email: '', sujet: '', message: '', site_web: '' })
const etat = ref<'saisie' | 'envoi' | 'envoye'>('saisie')
const enCours = computed(() => etat.value === 'envoi')
/** Clé de traduction du message d'erreur. */
const erreur = ref('')
const confirmation = ref<HTMLElement | null>(null)

// La session est rétablie après le montage ; une saisie déjà faite est gardée.
watch(() => userStore.user, (membre) => {
  if (!membre) return
  formulaire.nom ||= userStore.fullName.trim()
  formulaire.email ||= membre.email
}, { immediate: true })

const envoyer = async () => {
  if (enCours.value) return
  erreur.value = ''
  if (!formulaire.nom.trim() || !formulaire.sujet.trim() || formulaire.message.trim().length < MESSAGE_MIN) {
    erreur.value = 'apropos.contact.erreur_champs'
    return
  }
  etat.value = 'envoi'
  try {
    await $fetch(`${apiBase}/api/contact`, { method: 'POST', body: { ...formulaire } })
    formulaire.sujet = ''
    formulaire.message = ''
    etat.value = 'envoye'
    await nextTick()
    confirmation.value?.focus()
  }
  catch (e) {
    const statut = (e as { statusCode?: number }).statusCode
    erreur.value = statut === 400
      ? 'apropos.contact.erreur_champs'
      : statut === 429 ? 'apropos.contact.erreur_limite' : 'apropos.contact.erreur_envoi'
    etat.value = 'saisie'
  }
}
</script>
