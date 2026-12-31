<script setup lang="ts">
/** « Quel pays vous tient à cœur ? » : cinq pays, un autre, celui du compte, ou plus tard. La réponse reste sur l'appareil. */
const pays = defineModel<string>({ required: true })
const { x, appel, nomPays, dire, rater, compteRequis } = useAfroconnect()
const CINQ = ['us', 'sn', 'za', 'ke', 'cm']
const passe = useCookie<boolean>('afc_pays_passe', { maxAge: 31_536_000, sameSite: 'lax', default: () => false })
const autre = ref(false)
const enCours = ref(false)
const duCompte = async () => {
  if (!compteRequis() || enCours.value) return
  enCours.value = true
  try {
    const [moi, liste] = await Promise.all([appel<{ pays_residence_id?: string | null }>('GET', '/moi', undefined, '/auth'), appel<PaysAvis[]>('GET', '/pays')])
    const code = liste.find(p => p.id === moi.pays_residence_id)?.code
    if (code) pays.value = code.toLowerCase()
    else { dire(x('accueil.compte_sans_pays')); autre.value = true }
  }
  catch (e) { rater(e) }
  finally { enCours.value = false }
}
</script>

<template>
  <section v-if="pays || !passe" class="s coeur-pays">
    <span class="arb" aria-hidden="true"><img src="/afroconnect/arbre-pays.svg" alt=""></span>
    <div><h2>{{ pays ? nomPays(pays) : x('accueil.quel_pays') }}</h2><p>{{ x('accueil.quel_pays_t') }}</p>
      <p v-if="pays" class="rang s1"><slot /><button type="button" class="l" @click="pays = ''; autre = true">{{ x('accueil.changer_pays') }}</button></p>
      <template v-else>
        <div class="cinq-pays"><button v-for="c in CINQ" :key="c" type="button" @click="pays = c"><i><FilSilhouettePays :iso="c" :taille="54" /></i>{{ nomPays(c) }}</button><button type="button" class="plus" :aria-expanded="autre" @click="autre = !autre"><i><MarcheAzmIcone nom="plus" /></i>{{ x('accueil.autre_pays') }}</button></div>
        <AfroconnectChoixPays v-if="autre" v-model="pays" :libelle="x('accueil.autre_pays')" />
        <p class="rang s1"><button type="button" class="l" @click="passe = true">{{ x('accueil.passer') }}</button><button type="button" class="l" :disabled="enCours" @click="duCompte">{{ x('accueil.du_compte') }}</button></p>
      </template></div>
  </section>
</template>
