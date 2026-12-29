<script setup lang="ts">
/** L'espace d'un vérificateur agréé : ses dossiers seulement, et les seconds contrôles de son pays. */
import type { MembreMarche, TypeCompte } from '~/composables/useMarche'

definePageMeta({ layout: 'marche', middleware: 'auth' })
interface Dossier { id: string, numero: string, nom: string, type: TypeCompte, etat: string, pays: string, demande_le: string, signe_le: string | null, piece: string | null, quatre: string | null, mode: string | null, membre: MembreMarche }
interface Second { id: string, numero: string, nom: string, type: TypeCompte, pays: string, piece: string, quatre: string, mode: string, signe_le: string, organisme: string }
const { x, appel, dire, rater, messageErreur, nom, formaterDateCourte } = useMarche()
useHead({ title: () => `${x('verif.titre')} | AfroZmarket` })
const { data: d, refresh, error, status } = useAsyncData('azm-verificateur', () => appel<{ agrements: Array<{ organisme: string, genre: string, pays: string }>, dossiers: Dossier[], seconds: Second[] }>('GET', '/verificateur/dossiers'), { server: false })
useRelireConnecte(refresh)
const PIECES: Record<TypeCompte, number> = { part: 4, com: 4, ass: 3, adm: 4 }
const vu = ref<Dossier | null>(null)
const f = reactive({ piece: '', quatre: '', mode: 'personne', bonne_foi: false, sans_lien: false, motif: '' })
const refuser = ref(false)
const envoi = ref(false)
const ouvrir = (y: Dossier) => { vu.value = y; refuser.value = false; Object.assign(f, { piece: x(`verif.p_${y.type}_1`), quatre: '', mode: 'personne', bonne_foi: false, sans_lien: false, motif: '' }) }
const agir = async (g: () => Promise<unknown>, mot: string) => {
  envoi.value = true
  try { await g(); dire(x(mot)); vu.value = null; await refresh() }
  catch (e) { rater(e) }
  finally { envoi.value = false }
}
const signer = (accepte: boolean) => agir(() => appel('POST', `/verificateur/dossiers/${vu.value!.id}`, { accepte, ...f }), accepte ? 'verif.signe' : 'verif.refuse')
const attente = computed(() => (d.value?.dossiers ?? []).filter(y => y.etat === 'demandee'))
const faits = computed(() => (d.value?.dossiers ?? []).filter(y => y.etat !== 'demandee'))
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('verif.titre')" :texte="x('verif.texte')" />
    <div class="w s2">
      <p v-if="error" class="vide">{{ messageErreur(error) }}</p><p v-else-if="!d || status === 'pending'" class="nt">{{ x('commun.chargement') }}</p>
      <template v-else><p>{{ x('verif.agree') }} <b>{{ d.agrements.map(a => `${a.organisme}, ${nom(a.pays)}`).join(' ; ') }}</b></p>
        <div class="g g73 s2"><div class="form" style="align-content: start"><section class="c"><h2>{{ x('verif.a_voir') }}</h2><ul v-if="attente.length" class="lg"><li v-for="y in attente" :key="y.id"><div style="flex: 1"><b>{{ y.numero }} · {{ y.nom }}</b><small>{{ x(`verif.v_${y.type}`) }} · {{ formaterDateCourte(y.demande_le) }}</small></div><button type="button" class="b petit" @click="ouvrir(y)">{{ x('verif.ouvrir') }}</button></li></ul><p v-else class="vide">{{ x('verif.aucun') }}</p></section>
            <section v-if="d.seconds.length" class="c"><h2>{{ x('verif.seconds') }}</h2><p>{{ x('verif.seconds_t') }}</p><ul class="lg"><li v-for="y in d.seconds" :key="y.id"><div style="flex: 1"><b>{{ y.numero }} · {{ y.nom }}</b><small>{{ y.piece }}, {{ y.quatre }} · {{ x(`verif.m_${y.mode}`) }} · {{ y.organisme }}, {{ formaterDateCourte(y.signe_le) }}</small></div><button type="button" class="b petit" :disabled="envoi" @click="agir(() => appel('POST', `/verificateur/seconds/${y.id}`, { conforme: true }), 'verif.note')">{{ x('verif.conforme') }}</button><button type="button" class="b petit" :disabled="envoi" @click="agir(() => appel('POST', `/verificateur/seconds/${y.id}`, { conforme: false }), 'verif.note')">{{ x('verif.revoir') }}</button></li></ul></section>
            <section v-if="faits.length" class="c"><h2>{{ x('verif.faits') }}</h2><ul class="lg"><li v-for="y in faits" :key="y.id"><div style="flex: 1"><b>{{ y.numero }} · {{ y.nom }}</b><small>{{ y.signe_le ? formaterDateCourte(y.signe_le) : '' }}{{ y.piece ? ` · ${y.piece}, ${y.quatre}` : '' }}</small></div><span class="jeton" :class="y.etat === 'acceptee' ? 'n2' : 'n0'"><MarcheAzmIcone :nom="y.etat === 'acceptee' ? 'check' : 'x'" />{{ x(y.etat === 'acceptee' ? 'moi.ok' : 'moi.non') }}</span></li></ul></section></div>
          <section class="c" style="align-self: start"><h2>{{ x('verif.garde') }}</h2><ul class="gar"><li v-for="i in 3" :key="i"><MarcheAzmIcone nom="check" />{{ x(`verif.garde_${i}`) }}</li><li class="no"><MarcheAzmIcone nom="x" />{{ x('verif.garde_non') }}</li></ul><p class="av s2"><MarcheAzmIcone nom="scale" />{{ x('verif.vingt') }}</p></section></div></template>
    </div>
    <MarcheAzmFenetre v-if="vu" :model-value="true" :titre="x('verif.dossier', { numero: vu.numero })" @update:model-value="vu = null"><dl class="def"><div><dt>{{ x('verif.nom') }}</dt><dd>{{ vu.nom }}</dd></div><div><dt>{{ x('filieres.pays') }}</dt><dd>{{ nom(vu.pays) }}</dd></div><div><dt>{{ x('verif.verifier') }}</dt><dd>{{ x(`verif.v_${vu.type}`) }}</dd></div></dl>
      <form v-if="!refuser" class="form s2" @submit.prevent="signer(true)"><label class="ch">{{ x('verif.piece') }}<select v-model="f.piece"><option v-for="i in PIECES[vu.type]" :key="i" :value="x(`verif.p_${vu.type}_${i}`)">{{ x(`verif.p_${vu.type}_${i}`) }}</option></select></label><div class="g g2"><label class="ch">{{ x('verif.quatre') }}<input v-model="f.quatre" minlength="4" maxlength="4" autocomplete="off" required></label><label class="ch">{{ x('verif.rencontre') }}<select v-model="f.mode"><option value="personne">{{ x('verif.m_personne') }}</option><option value="visio">{{ x('verif.m_visio') }}</option></select></label></div><label class="coche"><input v-model="f.bonne_foi" type="checkbox" required>{{ x('verif.vu') }}</label><label class="coche"><input v-model="f.sans_lien" type="checkbox" required>{{ x('verif.lien') }}</label><div class="rang"><button class="b p" :disabled="envoi">{{ x('verif.signer') }}</button><button type="button" class="b" @click="refuser = true">{{ x('verif.refuser') }}</button></div></form>
      <form v-else class="form s2" @submit.prevent="signer(false)"><label class="ch">{{ x('verif.manque') }}<textarea v-model="f.motif" rows="3" maxlength="300" required /></label><div class="rang"><button class="b p" :disabled="envoi">{{ x('verif.refuser') }}</button><button type="button" class="b" @click="refuser = false">{{ x('commun.precedent') }}</button></div></form></MarcheAzmFenetre>
  </div>
</template>
