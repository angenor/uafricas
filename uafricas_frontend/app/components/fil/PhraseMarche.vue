<script setup lang="ts">
/** « Que voulez-vous faire ? » : vendre ou acheter en une phrase, depuis l'accueil d'AfricanS. */
const { t } = useI18n()
const { texte, suggestions, compris, envoyer: mener, charger } = usePhraseMarche()
const id = useId()
const rate = ref('')
const envoyer = async () => { rate.value = await mener() }
watch(texte, () => { rate.value = '' })
</script>

<template>
  <form class="rounded-lg bg-af-surface px-3 py-3.5 md:px-[18px]" @submit.prevent="envoyer">
    <label :for="id" class="text-[16px]/[1.4] font-semibold text-af-encre">{{ t('afrozmarket.partout.question') }}</label>
    <div class="mt-2 flex gap-2">
      <input :id="id" v-model="texte" maxlength="200" autocomplete="off" enterkeyhint="go" :placeholder="t('afrozmarket.phrase.exemple')" class="min-h-[46px] min-w-0 flex-1 rounded border border-af-atone-2 bg-af-surface px-3.5 text-[16px] text-af-encre placeholder:text-af-atone focus:outline-2 focus:outline-af-indigo" @focus="charger">
      <button class="min-h-[46px] rounded border border-af-encre px-4 font-semibold text-af-encre transition-colors duration-150 hover:bg-af-sable">{{ t('afrozmarket.partout.trouver') }}</button>
    </div>
    <ul v-if="suggestions.length" class="mt-2 divide-y divide-af-bordure rounded border border-af-bordure"><li v-for="s in suggestions" :key="s.vers"><NuxtLink :to="s.vers" class="flex min-h-11 items-center px-3.5 text-af-encre hover:bg-af-sable">{{ s.n }}</NuxtLink></li></ul>
    <p v-if="compris.length" class="mt-2 text-[14px]/[1.4] text-af-corps" role="status">{{ t('afrozmarket.phrase.compris') }} <b class="text-af-encre">{{ compris.join(' · ') }}</b></p>
    <p v-if="rate" class="mt-2 text-[14px]/[1.4] text-af-live" role="alert">{{ rate }}</p>
  </form>
</template>
