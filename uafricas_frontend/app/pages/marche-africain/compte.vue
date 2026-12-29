<script setup lang="ts">
/**
 * Mon compte du marché : gris, orange (courriel et téléphone), vert (vu par un
 * vérificateur agréé que le membre choisit). Aucune copie de pièce n'est demandée.
 */
import type { TypeCompte } from '~/composables/useMarche'

definePageMeta({ layout: 'marche', middleware: 'auth' })
const R = '/marche-africain'
const { x, appel, dire, rater, compte, chargerCompte, nom, formaterDateCourte } = useMarche()
const { renvoyerVerification } = useAuth()
const userStore = useUserStore()
const route = useRoute()
useHead({ title: () => `${x('compte.titre')} | AfroZmarket` })
const TYPES: Array<[TypeCompte, string]> = [['part', 'user'], ['com', 'building-store'], ['adm', 'building-bank'], ['ass', 'users-group']]
const f = reactive({ type_compte: 'part' as TypeCompte, nom_affiche: '', telephone: '' })
const code = ref('')
const codeParti = ref(false)
const envoi = ref(false)
const reponse = ref('')
const relire = async () => {
  const c = await chargerCompte(true)
  if (c) Object.assign(f, { type_compte: c.type_compte, nom_affiche: c.nom_affiche ?? '', telephone: c.telephone ?? '' })
}
onMounted(relire)
watch(() => userStore.isAuthenticated, v => { if (v && !compte.value) relire() })
const agir = async (g: () => Promise<unknown>, mot?: string) => {
  envoi.value = true
  try { await g(); await relire(); if (mot) dire(x(mot)); return true }
  catch (e) { rater(e); return false }
  finally { envoi.value = false }
}
const enregistrer = async () => {
  const tel = f.telephone
  if (!await agir(() => appel('PUT', '/compte', { type_compte: f.type_compte, nom_affiche: f.nom_affiche || null, ...(tel.trim() ? { telephone: tel } : {}) }), 'compte.enregistre')) return
  if (compte.value?.sms && tel.trim() && !compte.value.telephone_confirme) envoyerCode()
}
const envoyerCode = async () => { if (await agir(() => appel('POST', '/compte/code', { telephone: f.telephone }), 'compte.code_parti')) codeParti.value = true }
const validerCode = async () => { if (await agir(() => appel('POST', '/compte/code/valider', { code: code.value }), 'compte.tel_ok')) codeParti.value = false }
const renvoyer = () => agir(() => renvoyerVerification(compte.value!.courriel), 'compte.courriel_parti')
const retour = computed(() => { const v = route.query.retour; return v === 'publier' ? `${R}/publier` : typeof v === 'string' && /^[0-9a-f-]{36}$/i.test(v) ? `${R}/${v}?ecrire=1` : '' })

/* ---- passer au vert ---- */
interface Verificateur { id: string, genre: string, organisme: string, pays: string }
const pays = ref('')
watch(compte, c => { pays.value ||= c?.pays ?? '' }, { immediate: true })
const { data: verificateurs } = useAsyncData('azm-verificateurs', () => appel<Verificateur[]>('GET', '/verificateurs'), { server: false })
const ici = computed(() => (verificateurs.value ?? []).filter(v => v.pays === pays.value && (f.type_compte !== 'com' || v.genre !== 'poli')))
const choisi = ref('')
const nomDossier = ref('')
watch(compte, c => { nomDossier.value ||= c?.nom_affiche ?? '' }, { immediate: true })
const ICONE: Record<string, string> = { cham: 'building-bank', mair: 'building', poli: 'shield-check', mode: 'user' }
const demander = () => agir(() => appel('POST', '/verifications', { type_compte: f.type_compte, nom: nomDossier.value, pays: pays.value, verificateur_id: choisi.value }), 'compte.demande')
const annuler = () => agir(() => appel('DELETE', `/verifications/${dossier.value!.id}`))
interface Dossier { id: string, numero: string, etat: string, type: string, nom: string, pays: string, organisme: string, motif: string | null, valide_jusque: string | null, signe_le: string | null }
const dossier = computed(() => (compte.value as unknown as { dossier: Dossier | null } | null)?.dossier ?? null)
const refaire = ref(false)
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('compte.titre')" :texte="x('compte.texte')" />
    <div class="w s2">
      <ol class="g g3 niveaux3" style="list-style: none"><li v-for="(k, i) in ['gris', 'orange', 'vert']" :key="k" class="c" :class="[['', 'o', 'v'][i], { pale: compte?.niveau === i }]" :aria-current="compte?.niveau === i ? 'step' : undefined"><MarcheAzmIcone class="gd" :nom="['shield', 'shield-half', 'shield-check'][i]!" /><span><b class="gros" style="font-size: 1.25rem">{{ x(k === 'vert' ? 'compte.verifie' : `niveaux.${k}`) }}</b><small style="display: block">{{ x(`compte.n_${k}`) }}</small></span></li></ol>
      <p v-if="!compte" class="nt s">{{ x('commun.chargement') }}</p>
      <template v-else>
        <section v-if="compte.etat !== 'actif'" class="c s" role="alert"><h2>{{ x(`compte.${compte.etat}`) }}</h2><p>{{ x(`compte.${compte.etat}_t`) }}</p><p v-if="compte.reponse" class="bulle s2">{{ compte.reponse }}</p><form v-else-if="compte.etat === 'suspendu'" class="form s2" @submit.prevent="agir(() => appel('POST', '/compte/reponse', { texte: reponse }), 'compte.repondu')"><label class="ch">{{ x('compte.votre_reponse') }}<textarea v-model="reponse" rows="4" minlength="5" maxlength="1500" required /></label><div><button class="b p" :disabled="envoi">{{ x('commun.envoyer') }}</button></div></form></section>
        <p v-if="retour && compte.niveau > 0" class="s"><NuxtLink class="b p" :to="retour"><MarcheAzmIcone nom="arrow-right" />{{ x('compte.reprendre') }}</NuxtLink></p>
        <div class="g g73 s"><section class="c"><h2>{{ x('compte.qui') }}</h2><form class="form s2" @submit.prevent="enregistrer"><div class="g g4" role="group"><button v-for="[k, i] in TYPES" :key="k" type="button" class="outil centre" :aria-pressed="f.type_compte === k" @click="f.type_compte = k"><MarcheAzmIcone :nom="i" /><b>{{ x(`compte.t_${k}`) }}</b></button></div>
              <label class="ch">{{ x(f.type_compte === 'part' ? 'publier.votre_nom' : 'publier.nom_org') }}<input v-model="f.nom_affiche" maxlength="80" autocomplete="name"></label><p class="nt">{{ x('compte.nom_aide') }}</p>
              <div class="g g2"><div class="ch">{{ x('compte.courriel') }}<span style="overflow-wrap: anywhere">{{ compte.courriel }}</span><span class="jeton" :class="compte.courriel_confirme ? 'n2' : 'n0'"><MarcheAzmIcone :nom="compte.courriel_confirme ? 'check' : 'clock'" />{{ x(compte.courriel_confirme ? 'compte.confirme' : 'compte.a_confirmer') }}</span><button v-if="!compte.courriel_confirme" type="button" class="l" :disabled="envoi" @click="renvoyer">{{ x('compte.renvoyer') }}</button></div>
                <label class="ch">{{ x('compte.telephone') }}<input v-model="f.telephone" type="tel" maxlength="40" placeholder="+221 77 000 00 00" autocomplete="tel"><span v-if="compte.telephone" class="jeton" :class="compte.telephone_confirme || !compte.sms ? 'n2' : 'n0'"><MarcheAzmIcone :nom="compte.telephone_confirme || !compte.sms ? 'check' : 'clock'" />{{ x(compte.telephone_confirme ? 'compte.confirme' : compte.sms ? 'compte.a_confirmer' : 'compte.renseigne') }}</span></label></div>
              <p class="av"><MarcheAzmIcone nom="eye-off" />{{ x('publier.cache') }}</p><div class="rang"><button class="b p" :disabled="envoi">{{ x('compte.enregistrer') }}</button><button v-if="compte.sms && compte.telephone && !compte.telephone_confirme && !codeParti" type="button" class="b" :disabled="envoi" @click="envoyerCode">{{ x('compte.envoyer_code') }}</button></div></form>
            <form v-if="codeParti" class="form s2" @submit.prevent="validerCode"><label class="ch">{{ x('compte.code') }}<input v-model="code" inputmode="numeric" maxlength="6" pattern="[0-9]{6}" autocomplete="one-time-code" required></label><div><button class="b p" :disabled="envoi">{{ x('compte.valider') }}</button></div></form></section>
          <div class="form" style="align-content: start">
            <section v-if="dossier?.etat === 'acceptee' && !refaire" class="c form"><h2>{{ x('compte.preuve') }}</h2><MarcheAzmNiveau :niveau="compte.niveau" :type="compte.type" /><dl class="def"><div><dt>{{ x('compte.par') }}</dt><dd>{{ dossier.organisme }}, {{ nom(dossier.pays) }}</dd></div><div v-if="dossier.signe_le"><dt>{{ x('compte.le') }}</dt><dd>{{ formaterDateCourte(dossier.signe_le) }}</dd></div><div v-if="dossier.valide_jusque"><dt>{{ x('compte.valable') }}</dt><dd>{{ formaterDateCourte(dossier.valide_jusque) }}</dd></div></dl><p class="nt">{{ x('annonce.vert') }}</p><button type="button" class="l" style="justify-self: start" @click="refaire = true">{{ x('compte.refaire') }}</button></section>
            <section v-else-if="dossier?.etat === 'demandee'" class="c form"><h2>{{ x('compte.rendez_vous') }}</h2><p>{{ x('compte.montrez') }} <b>{{ dossier.organisme }}, {{ nom(dossier.pays) }}</b></p><p class="grand" style="font-size: 2rem">{{ dossier.numero }}</p><p class="nt">{{ x('compte.sallume') }}</p><button type="button" class="l" style="justify-self: start" :disabled="envoi" @click="annuler">{{ x('compte.changer') }}</button></section>
            <section v-else class="c form"><h2>{{ x('compte.vert') }}</h2><p v-if="dossier?.motif" class="av" role="status"><MarcheAzmIcone nom="info-circle" /><span><b>{{ x('compte.refus') }}</b> {{ dossier.motif }}</span></p><p>{{ x(`compte.vert_${f.type_compte}`) }}</p>
              <p v-if="compte.niveau < 1" class="nt">{{ x('compte.dabord') }}</p><template v-else><MarcheAzmChoixPays v-model="pays" :libelle="x('filieres.pays')" /><div v-if="ici.length" class="form" style="gap: .5rem" role="group"><button v-for="v in ici" :key="v.id" type="button" class="voisin" :aria-pressed="choisi === v.id" @click="choisi = v.id"><MarcheAzmIcone :nom="ICONE[v.genre]!" /><span><b>{{ v.organisme }}</b><small>{{ x(`compte.g_${v.genre}`) }}</small></span></button><label class="ch">{{ x('compte.nom_piece') }}<input v-model="nomDossier" maxlength="120" required></label><div><button type="button" class="b p" :disabled="envoi || !choisi || nomDossier.trim().length < 2" @click="demander">{{ x('compte.demander') }}</button></div></div><p v-else-if="pays && verificateurs" class="vide">{{ x('compte.aucun_verificateur', { pays: nom(pays) }) }}</p></template><p class="av"><MarcheAzmIcone nom="lock" />{{ x('compte.papiers') }}</p></section></div></div>
      </template>
    </div>
  </div>
</template>
