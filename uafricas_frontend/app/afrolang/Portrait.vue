<template>
<span class="portrait" aria-hidden="true"><img v-if="m.photo" :src="m.photo" alt=""><b v-else-if="m.initiales">{{ m.initiales }}</b><img v-else-if="m.logo" src="/afrolang/images/logo-africans.png" alt=""><svg v-else viewBox="0 0 48 48"><rect width="48" height="48" :fill="m.b"/><path d="M6 50c1-12 8-17 18-17s17 5 18 17Z" :fill="m.h"/><path d="M20 27h8v8q-4 4-8 0z" :fill="m.p"/><circle v-if="m.f === 'boule'" cx="24" cy="16" r="13" :fill="m.c"/><ellipse cx="24" cy="21" rx="8.500" ry="10" :fill="m.p"/><path v-if="m.f === 'ras'" d="M15 19c0-14 18-14 18 0-3-6-15-6-18 0Z" :fill="m.c"/><path v-else-if="m.f === 'bonnet'" d="M15 17V8h18v9q-9-4-18 0Z" :fill="m.c"/><template v-else-if="m.f === 'foulard'"><path d="M14 19C12 6 36 6 34 19q-10-7-20 0Z" :fill="m.c"/><path d="M30 9c5-6 10-3 8 2-2 3-6 3-8 1Z" :fill="m.c"/></template><path v-else d="M15.500 18q8.500-7 17 0-2-7-8.500-7t-8.500 7Z" :fill="m.c"/><path d="M20 22v.1M28 22v.1" stroke="#1B0E07" stroke-width="2.200" stroke-linecap="round"/><path d="M20.500 26q3.500 3 7 0" stroke="#1B0E07" stroke-width="1.500" fill="none" stroke-linecap="round"/></svg></span>
</template>

<script>
import { MEMBRES } from './contenus.js';

export default {
  props: { qui: String },
  computed: { m() { return MEMBRES[this.qui]; } },
};
</script>
