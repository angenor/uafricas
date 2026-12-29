<script setup lang="ts">
/** « Non » : seul l'auteur dépose. On peut l'inviter, par son courriel, ou copier le message pour sa page. */
const { t } = useI18n()
const { inviterAuteur, messageErreur } = useDepotLibrafrica()
const { public: { siteUrl } } = useRuntimeConfig()
const f = reactive({ titre: '', nom: '', courriel: '' })
const enCours = ref(false)
const envoye = ref(false)
const erreur = ref('')
const copie = ref(false)
const parCourriel = computed(() => f.courriel.includes('@') && !/^https?:/i.test(f.courriel.trim()))
const message = computed(() => t('librafrica.depot.invitation_message', { nom: f.nom, titre: f.titre, lien: `${String(siteUrl).replace(/\/$/, '')}/bibliotheque/numerique?vue=partager` }))
const aCopier = ref(false)

async function inviter() {
  erreur.value = ''
  if (!parCourriel.value) { aCopier.value = true; return }
  enCours.value = true
  try { await inviterAuteur({ ...f }); envoye.value = true }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
async function copier() {
  try { await navigator.clipboard.writeText(message.value); copie.value = true }
  catch { copie.value = false }
}
</script>

<template>
  <section class="mb-5 flex items-center gap-4 rounded-lg bg-af-chocolat-fonce p-5 text-af-surface md:gap-[22px] md:p-[30px]" role="status">
    <i class="grid size-14 shrink-0 place-items-center rounded-full bg-af-sable text-af-chocolat-fonce md:size-[72px]"><LibrafricaIcone nom="cadenas" class="md:size-9" /></i>
    <div><h2 class="mb-1.5 font-(family-name:--font-af-titre) text-[25px] leading-tight !text-af-surface md:text-[28px]">{{ t('librafrica.depot.pas_possible') }}</h2><p class="text-[19px] leading-[1.45]">{{ t('librafrica.depot.pas_possible_texte') }}</p></div>
  </section>
  <section :class="BLOC_LIBRAFRICA">
    <h2>{{ t('librafrica.depot.inviter_titre') }}</h2>
    <p class="-mt-2.5 mb-[18px] text-af-atone">{{ t('librafrica.depot.inviter_texte') }}</p>
    <p v-if="envoye" role="status" class="flex items-center gap-3 rounded-lg border-2 border-af-vert bg-af-vert/10 p-4 font-semibold"><LibrafricaIcone nom="coche" class="text-af-vert" />{{ t('librafrica.depot.invite') }}</p>
    <form v-else @submit.prevent="inviter">
      <label class="mb-[18px]" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.titre') }}<input v-model="f.titre" required maxlength="300" :class="CHAMP_LIBRAFRICA"></label>
      <div class="grid gap-[18px] md:grid-cols-2">
        <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.nom_auteur') }}<input v-model="f.nom" required maxlength="160" :class="CHAMP_LIBRAFRICA"></label>
        <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.courriel_ou_page') }}<input v-model="f.courriel" required maxlength="254" :class="CHAMP_LIBRAFRICA" @input="aCopier = false"></label>
      </div>
      <div v-if="aCopier" class="mt-[18px] rounded-lg bg-af-fond p-4">
        <p class="mb-2">{{ t('librafrica.depot.message_page') }}</p>
        <p class="rounded bg-af-surface p-3.5 whitespace-pre-line [overflow-wrap:anywhere]">{{ message }}</p>
        <button type="button" class="mt-3" :class="BOUTON_LIBRAFRICA" @click="copier">{{ t(copie ? 'librafrica.depot.copie' : 'librafrica.depot.copier') }}</button>
      </div>
      <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>
      <button class="mt-[22px]" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('librafrica.depot.inviter') }}</button>
    </form>
  </section>
</template>
