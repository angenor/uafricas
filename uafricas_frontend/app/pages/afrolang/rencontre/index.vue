<script setup lang="ts">
import { useUserStore } from '~/stores/user'
import { messageErreurRencontre } from '~/composables/useRencontres'

/**
 * Rejoindre une rencontre privée d'AfroLang avec le code que son guide a donné
 * (étape 2). Le serveur limite les essais ; un code juste donne une place et
 * mène à la page de la rencontre.
 */
definePageMeta({ layout: false })

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { rejoindre } = useRencontres()

useHead({ title: () => `${t('afrolang.rencontre.code_titre')} - AfricanS` })

const code = ref(typeof route.query.code === 'string' ? route.query.code : '')
const message = ref('')
const occupe = ref(false)

const valider = async () => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion(route.fullPath)
  if (occupe.value || !code.value.trim()) return
  occupe.value = true
  message.value = ''
  try {
    const r = await rejoindre(code.value)
    await router.push(`/afrolang/rencontre/${r.id}`)
  }
  catch (e) {
    message.value = messageErreurRencontre(e) || t('commun.etats.erreur_generique')
  }
  finally {
    occupe.value = false
  }
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Afrolang', vers: '/afrolang' }, { libelle: t('afrolang.rencontre.code_titre') }]" />
    </template>

    <form class="mx-auto flex max-w-md flex-col gap-4" @submit.prevent="valider">
      <h1 class="text-[28px]/[1.15] text-af-encre">{{ t('afrolang.rencontre.code_titre') }}</h1>
      <p class="text-[16px]/[1.5] text-af-corps">{{ t('afrolang.rencontre.code_intro') }}</p>
      <label class="flex flex-col gap-1 text-[15px] text-af-encre">
        {{ t('afrolang.rencontre.code_champ') }}
        <input
          v-model="code"
          required
          maxlength="12"
          autocomplete="off"
          autocapitalize="characters"
          spellcheck="false"
          class="h-12 rounded border border-af-bordure bg-af-surface px-3 font-mono text-[22px] uppercase tracking-[0.2em] text-af-encre focus-visible:outline-2 focus-visible:outline-af-chocolat"
        >
      </label>
      <p v-if="message" class="text-af-faux" role="alert">{{ message }}</p>
      <AfricansBouton type="submit" :desactive="occupe" :tourne="occupe" :icone="occupe ? 'fa-solid fa-rotate-right' : 'fa-solid fa-key'">
        {{ t('afrolang.rencontre.code_valider') }}
      </AfricansBouton>
    </form>
  </NuxtLayout>
</template>
