<script setup lang="ts">
import { VILLES_AFRIQUE } from '~/afroconnect/phrase'

/** Cap sur la ville : on donne une ville, on touche son pays. La liste double la carte pour le clavier. */
definePageMeta({ layout: 'afroconnect' })
const { x, appel, nomPays } = useAfroconnect()
const { jouer } = useSonsJeu()
const ville = ref(VILLES_AFRIQUE[0]!)
const choix = ref('')
const liste = ref('')
const serie = ref(0)
const avis = ref<Array<{ code: string, avis: number }>>([])
const pays = usePaysAfc()
const codes = new Set(VILLES_AFRIQUE.map(v => v.pays))
const suivante = () => { ville.value = melanger(VILLES_AFRIQUE.filter(v => v.pays !== ville.value.pays))[0]!; choix.value = ''; liste.value = '' }
onMounted(async () => { suivante(); avis.value = await appel<{ pays: Array<{ code: string, avis: number }> }>('GET', '/accueil').then(r => r.pays).catch(() => []) })
const repondre = (c: string) => { const iso = c.toLowerCase(); if (choix.value || !iso) return; choix.value = iso; const ok = iso === ville.value.pays; serie.value = ok ? serie.value + 1 : 0; jouer(ok ? 'juste' : 'faux') }
const ici = computed(() => avis.value.find(p => p.code === ville.value.pays)?.avis ?? 0)
const teinte = (_n: number, iso: string) => { const c = iso.toLowerCase(); return choix.value && c === ville.value.pays ? '#187A18' : c === choix.value ? '#DB8646' : '#F3E1D3' }
</script>

<template>
  <AfroconnectActivite cle="geo" decor="espace">
    <div class="c g g73">
      <ClientOnly><CommonCarteAfriqueValeurs :comptes="{}" :selected-iso="choix || null" :couleur="teinte" :libelle-bulle="() => ''" cliquable-a-zero masquer-noms @select="repondre" /></ClientOnly>
      <div><div class="tt"><strong class="jeton n1">{{ x('activites.serie', { n: serie }) }}</strong><h2 class="s1">{{ x('cap.ou', { ville: ville.nom }) }}</h2></div>
        <form v-if="!choix" class="form" @submit.prevent="repondre(liste)"><p>{{ x('cap.touchez') }}</p><label class="ch">{{ x('cap.liste') }}<select v-model="liste"><option value="">{{ x('commun.choisir') }}</option><option v-for="p in pays.filter(p => codes.has(p.code))" :key="p.code" :value="p.code">{{ p.nom }}</option></select></label><button class="b" :disabled="!liste">{{ x('cap.valider') }}</button></form>
        <div v-else role="status"><p class="verdict" :class="{ bon: choix === ville.pays }"><MarcheAzmIcone :nom="choix === ville.pays ? 'check' : 'x'" />{{ choix === ville.pays ? x('cap.exact') : x('cap.non', { pays: nomPays(choix) }) }}</p><p>{{ x('cap.ici', { ville: ville.nom, pays: nomPays(ville.pays) }) }}</p><p>{{ ici ? x('cap.recherches', { n: ici }, ici) : x('cap.personne') }}</p>
          <div class="rang s1"><button type="button" class="b p" @click="suivante">{{ x('cap.suivante') }}</button><NuxtLink v-if="ici" class="b" :to="`/retrouve-amis/rechercher?pays=${ville.pays}`">{{ x('cap.avis') }}</NuxtLink></div></div></div>
    </div>
  </AfroconnectActivite>
</template>
