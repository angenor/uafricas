<script setup lang="ts">
const { t } = useI18n()
</script>

<template>
  <button type="button" class="ac-veiller">
    <svg width="24" height="28" viewBox="0 0 24 28" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" stroke-linecap="round" aria-hidden="true"><path d="M12 2l9.5 3.6v7.6c0 6-4 10.3-9.500 12.800C6.500 23.500 2.500 19.200 2.500 13.200V5.600z" /><path d="M7.800 13.600l3 3 5.600-6" /></svg>
    <span><b>{{ t('afrolang.moderer.titre') }}</b><small>{{ t('afrolang.moderer.sous_titre') }}</small></span>
  </button>
</template>
