<script setup lang="ts">
/** « La route aujourd'hui » : dite par les usagers, sûre à trois voix ou par un compte officiel d'un des deux pays. */
import { cleRoute } from '~/marche/calculs'
import type { EtatDeRoute } from '~/composables/useEtatsRoutes'

const props = defineProps<{ de: string, vers: string, etat: EtatDeRoute | null }>()
const emit = defineEmits<{ change: [] }>()
const { x, appel, dire, rater } = useMarche()
const { redirigerVersConnexion } = useAuth()
const ICONE = { ouverte: 'check', lente: 'clock', fermee: 'road-off' } as const
const ouverte = ref(false)
const envoi = ref(false)
const f = reactive({ etat: '', texte: '', source: '' })
const r = computed(() => (props.etat?.etat ? props.etat : null))
const envoyer = async (etat: string, texte = '', source = '') => {
  if (!useUserStore().isAuthenticated) return redirigerVersConnexion()
  if (!etat) return dire(x('etat.choisir'), true)
  envoi.value = true
  try { await appel('PUT', `/routes/${cleRoute(props.de, props.vers)}`, { etat, texte: texte || null, source: source || null }); ouverte.value = false; dire(x('etat.merci')); emit('change') }
  catch (e) { rater(e) }
  finally { envoi.value = false }
}
</script>

<template>
  <div class="bande claire">
    <span class="rond"><MarcheAzmIcone :nom="r ? ICONE[r.etat!] : 'road'" /></span>
    <div>
      <small>{{ x('etat.titre') }}</small>
      <h3>{{ r ? x(`etat.${r.etat}`) : x('etat.question') }} <span v-if="r" class="jeton" :class="r.sur ? 'n2' : 'n1'"><MarcheAzmIcone :nom="r.sur ? 'check' : 'clock'" />{{ x(r.sur ? r.officiel ? 'etat.officiel' : 'etat.confirme' : 'etat.a_confirmer') }}</span></h3>
      <p class="nt">{{ r ? r.texte || x('etat.usagers') : x('etat.invite') }} <a v-if="r?.source" class="l" :href="r.source" target="_blank" rel="noopener nofollow">{{ x('commun.source') }}</a></p>
      <p v-if="r && !r.sur" class="nt">{{ x('etat.voix', { n: r.voix }) }}</p>
    </div>
    <button v-if="r && r.le_mien !== r.etat" type="button" class="b" :disabled="envoi" @click="envoyer(r.etat!)"><MarcheAzmIcone nom="check" />{{ x('etat.je_confirme') }}</button>
    <button type="button" class="b" @click="ouverte = true">{{ x(r ? 'etat.change' : 'etat.renseigner') }}</button>
    <small style="width: 100%">{{ x('etat.regle') }}</small>
    <MarcheAzmFenetre v-model="ouverte" :titre="x('etat.fenetre')">
      <form class="form" @submit.prevent="envoyer(f.etat, f.texte.trim(), f.source.trim())">
        <label v-for="(i, k) in ICONE" :key="k" class="coche"><input v-model="f.etat" type="radio" :value="k"><MarcheAzmIcone :nom="i" />{{ x(`etat.${k}`) }}</label>
        <label class="ch">{{ x('etat.precision') }} <small>{{ x('commun.facultatif') }}</small><input v-model="f.texte" maxlength="160"></label>
        <label class="ch">{{ x('etat.lien') }} <small>{{ x('commun.facultatif') }}</small><input v-model="f.source" type="url" maxlength="300" placeholder="https://"></label>
        <button class="b p" :disabled="envoi">{{ x('commun.envoyer') }}</button>
      </form>
    </MarcheAzmFenetre>
  </div>
</template>
