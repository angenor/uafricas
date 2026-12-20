<template>
<a v-if="code && !vraie" class="ecoute pretee" :class="{ grand }" :href="'#/transmettre/' + code" :title="'Pas encore de vraie voix pour « ' + mot + ' ». Prête la tienne.'" @click.stop><Trait nom="micro"></Trait><span>Prête ta voix</span></a><button v-else type="button" class="ecoute" :class="{ grand, joue, vraie: !!vraie }" :aria-label="(vraie ? 'Écouter la vraie voix' : libelle) + ' : ' + mot" :title="vraie ? 'Voix de ' + vraie[1] + ' · Lingua Libre, ' + vraie[2] : null" @click.stop="jouer"><Trait nom="son"></Trait><span v-if="grand">{{ vraie ? 'Écouter la vraie voix' : libelle }}</span></button>
</template>

<script>
import { tambouriner } from './etoffe.js';
import Trait from './Trait.vue';
import { voixDe } from './commun.js';

export default {
  components: { Trait }, props: { mot: String, code: String, grand: Boolean, libelle: { type: String, default: 'Écouter le rythme' } }, data: () => ({ joue: false }),
  computed: { vraie() { return this.code ? voixDe(this.code, this.mot) : null; } },
  methods: { jouer() { if (this.vraie) { const a = new Audio(this.vraie[0]); this.joue = true; a.onended = a.onerror = () => { this.joue = false; }; a.play().catch(() => { this.joue = false; }); return; } const d = tambouriner(this.mot); this.joue = true; setTimeout(() => { this.joue = false; }, d || 400); } },
};
</script>
