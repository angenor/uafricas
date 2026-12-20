<template>
<span class="visa" :style="{ '--c': regime.couleur }">{{ court ? regime.court : regime.nom }}</span>
</template>

<script>
export default {
  props: { regime: { type: Object, required: true }, court: Boolean },
};
</script>
