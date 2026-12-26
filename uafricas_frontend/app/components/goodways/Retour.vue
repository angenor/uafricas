<script setup lang="ts">
import type { RouteLocationRaw } from 'vue-router'
/** « Retour » : à l'écran d'avant s'il est de Goodways, sinon à celui qui est donné. */
const props = defineProps<{ to: RouteLocationRaw }>()
const { t } = useI18n()
const router = useRouter()
const revenir = () => {
  const avant = window.history.state?.back
  if (typeof avant === 'string' && avant.split('?')[0] === router.currentRoute.value.path) router.back()
  else router.push(props.to)
}
</script>

<template>
  <div class="py-3.5"><GoodwaysBouton @click="revenir">{{ t('goodways.commun.retour') }}</GoodwaysBouton></div>
</template>
