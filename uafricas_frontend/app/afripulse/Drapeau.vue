<template>
<img class="drapeau" :src="'/afripulse/images/drapeaux/' + code + '.webp'" alt="" width="30" height="20">
</template>

<script>
export default {
  props: { code: { type: String, required: true } },
};
</script>
