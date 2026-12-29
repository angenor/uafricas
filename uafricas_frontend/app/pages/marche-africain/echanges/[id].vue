<script setup lang="ts">
/** Mener un échange à deux : chaque étape demande l'accord des deux membres. À l'arrivée, le tampon. */
import type { EchangeSuivi } from '~/composables/useMarche'

definePageMeta({ layout: 'marche', middleware: 'auth' })
const R = '/marche-africain'
const { x, appel, dire, rater, le, nom, formaterDateCourte } = useMarche()
const { listerConversations, demanderOuverture } = useMessagerie()
const id = useRoute().params.id as string
const { data: e, refresh, error, status } = useAsyncData(`azm-echange-${id}`, () => appel<EchangeSuivi>('GET', `/echanges/${encodeURIComponent(id)}`), { server: false })
useRelireConnecte(refresh)
useHead({ title: () => `${e.value?.produit ?? x('moi.echanges')} | AfroZmarket` })
const envoi = ref(false)
const accord = ref('')
watch(e, v => { if (v && !accord.value) accord.value = v.accord ?? '' })
const suivante = computed(() => (e.value ? e.value.etape + 1 : 0))
const jaiDit = computed(() => e.value?.mes_accords.includes(suivante.value) ?? false)
const autreADit = computed(() => e.value?.ses_accords.includes(suivante.value) ?? false)
const franchir = async () => {
  envoi.value = true
  try {
    const avant = e.value!.etape
    e.value = await appel<EchangeSuivi>('POST', `/echanges/${id}/etape`, { etape: suivante.value, accord: suivante.value === 3 ? accord.value : null })
    dire(x(e.value.termine_le ? 'echange.bravo' : e.value.etape > avant ? 'echange.avance' : 'echange.attend_autre', { nom: e.value.autre.nom }))
  }
  catch (err) { rater(err); await refresh() }
  finally { envoi.value = false }
}
const ecrire = async () => {
  await listerConversations()
  const [prenom = '', ...reste] = e.value!.autre.nom.split(' ')
  demanderOuverture({ id: e.value!.autre.id, nom: reste.join(' '), prenom, slug: null, photoUrl: null, fonction: null, pays: null })
}
const arreter = ref(false)
const retirer = async () => { try { await appel('DELETE', `/echanges/${id}`); dire(x('echange.retire')); navigateTo(`${R}/mon-marche`) } catch (err) { rater(err) } }
const partage = ref(false)
</script>

<template>
  <div>
    <div v-if="error" class="w s"><div class="vide">{{ x('echange.introuvable') }}<br><NuxtLink class="b" :to="`${R}/mon-marche`">{{ x('barre.moi') }}</NuxtLink></div></div>
    <p v-else-if="!e || status === 'pending'" class="w s nt">{{ x('commun.chargement') }}</p>
    <template v-else><MarcheAzmBandeau :titre="x(e.termine_le ? 'echange.votre_route' : 'echange.titre', { produit: e.produit })" :texte="x('moi.avec', { nom: e.autre.nom })"><MarcheAzmTampon v-if="e.termine_le" :haut="x('echange.ouverte')" bas="AfroZmarket" :centre="`${(e.de ?? '').toUpperCase()} → ${(e.vers ?? '').toUpperCase()}`" :sous="`${e.termine_le.slice(5, 7)}.${e.termine_le.slice(0, 4)}`" :filiere="e.filiere ?? 'autre'" :dit="x('echange.ouverte')" /></MarcheAzmBandeau>
      <div class="w s2 g g73"><section class="c"><MarcheAzmPetiteRoute v-if="e.de && e.vers" :de="e.de" :vers="e.vers" /><ol class="lg s2"><li v-for="i in 5" :key="i" style="align-items: start" :aria-current="i === suivante ? 'step' : undefined"><span class="rond" :style="i <= e.etape ? { background: 'var(--color-af-vert)', color: 'var(--color-af-surface)' } : undefined"><MarcheAzmIcone v-if="i <= e.etape" nom="check" /><template v-else>{{ i }}</template></span>
            <div style="flex: 1"><h3>{{ x(`echange.e${i}`) }}</h3><small>{{ x(`echange.e${i}_t`) }}{{ e.dates?.[i] ? ` ${formaterDateCourte(e.dates[i]!)}` : '' }}</small>
              <p v-if="i === 3 && e.accord && i !== suivante" class="bulle" style="white-space: pre-line">{{ e.accord }}</p>
              <div v-if="i === suivante" class="form" style="margin-top: .75rem"><label v-if="i === 3" class="ch">{{ x('echange.accord') }}<textarea v-model="accord" rows="3" maxlength="400" :placeholder="x('echange.accord_ex')" /></label><p v-if="autreADit && !jaiDit" class="av"><MarcheAzmIcone nom="check" />{{ x('echange.autre_dit', { nom: e.autre.nom }) }}</p><p v-if="jaiDit && (i !== 3 || accord === e.accord)" class="av"><MarcheAzmIcone nom="clock" />{{ x('echange.attend_autre', { nom: e.autre.nom }) }}</p><div v-else><button type="button" class="b p" :disabled="envoi || (i === 3 && !accord.trim())" @click="franchir">{{ x(i === 3 && autreADit && accord === e.accord ? 'echange.accepter' : `echange.fait${i}`) }}</button></div></div></div></li></ol><p class="nt">{{ x('echange.regle') }}</p></section>
        <aside class="form" style="align-content: start"><section class="c form"><template v-if="e.termine_le"><h2>{{ x('echange.racontez') }}</h2><p>{{ x('echange.racontez_t') }}</p><button type="button" class="b p" @click="partage = true"><MarcheAzmIcone nom="share" />{{ x('commun.partager') }}</button><NuxtLink class="b" to="/universite/gouvernance/goodways">{{ x('echange.pratique') }}</NuxtLink></template>
            <MarcheAzmMembre :membre="e.autre" /><button type="button" class="b" @click="ecrire"><MarcheAzmIcone nom="message" />{{ x('annuaire.lui_ecrire') }}</button><NuxtLink v-if="e.de && e.vers" class="b" :to="`${R}/route/${e.de}-${e.vers}${e.filiere ? `?produit=${e.filiere}` : ''}`"><MarcheAzmIcone nom="route" />{{ x('commun.voir_route') }}</NuxtLink><NuxtLink v-if="e.annonce" class="l" :to="`${R}/${e.annonce}`">{{ x('echange.annonce') }}</NuxtLink></section>
          <NuxtLink class="voisin" :to="`${R}/payer`"><MarcheAzmIcone nom="lock" /><span><b>{{ x('echange.payer') }}</b><small>{{ x('echange.payer_t') }}</small></span><MarcheAzmIcone class="fl" nom="arrow-right" /></NuxtLink><MarcheAzmPrudence /><button v-if="!e.termine_le" type="button" class="l" style="justify-self: start" @click="arreter = true">{{ x('echange.arreter') }}</button></aside></div>
      <MarcheAzmFenetre v-model="arreter" :titre="x('echange.arreter')"><p>{{ x('echange.arreter_t', { nom: e.autre.nom }) }}</p><div class="rang s2"><button type="button" class="b p" @click="retirer">{{ x('echange.arreter') }}</button><button type="button" class="b" @click="arreter = false">{{ x('commun.annuler') }}</button></div></MarcheAzmFenetre>
      <AfricansModalePartage v-if="partage" :is-open="partage" :titre="x('echange.ouverte')" :texte-partage="x('echange.partage', { produit: e.produit, a: nom(e.de), b: nom(e.vers), la: e.de ? le(e.de) : '', lb: e.vers ? le(e.vers) : '' })" @close="partage = false" /></template>
  </div>
</template>
