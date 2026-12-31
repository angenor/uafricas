<script setup lang="ts">
import { PORTRAIT_DEPART, type Portrait } from '~/afroconnect/portrait'

/**
 * Annoncer, en quatre pages : la personne, son visage (ou le décor d'une
 * rencontre), le lieu, les mots et la question secrète. Le serveur refait chaque
 * contrôle ; la réponse secrète part une fois et ne revient jamais.
 */
// Ouverte à tous : on écrit d'abord, le compte n'est demandé qu'au moment de publier.
definePageMeta({ layout: 'afroconnect' })
const { x, appel, dire, messageErreur, nomPays, annees, compteRequis } = useAfroconnect()
const depart = useState<BrouillonAvis | null>('afc_brouillon', () => null)
const d = depart.value
const id = d?.id
const nature = d?.nature ?? 'recherche'
const f = reactive({
  titre: d?.titre ?? '', prenom: d?.prenom ?? '', nom: d?.nom ?? '', surnom: d?.surnom ?? '',
  lien: (d?.lien ?? (nature === 'merci' ? 'bienfaiteurs' : nature === 'rencontre' ? 'rencontres' : '')) as LienAvis | '',
  decor: d?.decor ?? (nature === 'rencontre' ? 'ville' : ''),
  portrait: (d?.portrait ?? { ...PORTRAIT_DEPART }) as Portrait,
  lieu: d?.lieu ?? '', ville: d?.ville ?? '', pays: d?.pays ?? '', debut: d?.annee_debut ? String(d.annee_debut) : '', fin: d?.annee_fin ? String(d.annee_fin) : '',
  mots: d?.mots ?? '', comment: d?.comment ?? '', detail: d?.detail ?? '', question: d?.question ?? '', reponse: '',
  anonyme: d?.anonyme ?? false, adulte: false,
})
onMounted(() => { depart.value = null })
const pas = ref(1)
/** Ce qui était écrit avant la connexion : gardé en mémoire du navigateur seulement, jamais envoyé ni écrit sur le disque. */
const attente = useState<{ f: Record<string, unknown>, photo: { fichier: File, url: string, qui: 'elle' | 'moi' } | null } | null>('afc_attente', () => null)
const erreur = ref('')
const enCours = ref(false)
const tete = ref<HTMLElement | null>(null)
/** Choisir « Rencontres » dans la liste des liens fait de l'avis une rencontre : ni visage, ni description. */
const genre = computed(() => (nature === 'merci' ? 'merci' : f.lien === 'rencontres' ? 'rencontre' : 'recherche'))
const rencontre = computed(() => genre.value === 'rencontre')
const photo = ref<{ fichier: File, url: string, qui: 'elle' | 'moi' } | null>(null)
const choisirPhoto = (e: Event) => {
  const i = e.target as HTMLInputElement
  const p = i.files?.[0]
  i.value = ''
  if (!p) return
  if (!/^image\/(jpeg|png|webp)$/.test(p.type) || p.size > 8 * 1024 * 1024) { erreur.value = x('annoncer.photo_refusee'); return }
  oter()
  erreur.value = ''
  photo.value = { fichier: p, url: URL.createObjectURL(p), qui: 'elle' }
}
const oter = () => { if (photo.value) URL.revokeObjectURL(photo.value.url); photo.value = null }
onBeforeUnmount(() => { if (!attente.value) oter() })
onMounted(() => {
  if (!attente.value) return
  Object.assign(f, attente.value.f); photo.value = attente.value.photo; attente.value = null
  pas.value = 4
})
const an = (s: string) => /^\d{4}$/.test(s) && +s >= 1920 && +s <= new Date().getFullYear()
const controle = (): string => {
  if (pas.value === 1) {
    if (!f.lien) return 'e_lien'
    if (rencontre.value ? !f.titre.trim() : genre.value === 'merci' ? !f.titre.trim() && !f.prenom.trim() : !f.prenom.trim() && !f.surnom.trim()) return rencontre.value ? 'e_detail' : 'e_nom'
    if (!f.adulte) return 'e_adulte'
  }
  if (pas.value === 3) {
    if (!f.lieu.trim() && !f.ville.trim()) return 'e_lieu'
    if (!f.pays) return 'e_pays'
    if ((f.debut && !an(f.debut)) || (f.fin && !an(f.fin))) return 'e_annee'
    if (f.fin && (!f.debut || +f.fin < +f.debut)) return 'e_ordre'
  }
  if (pas.value === 4) {
    if (!f.mots.trim()) return 'e_mots'
    if (!f.question.trim() || (!f.reponse.trim() && !id)) return 'e_question'
  }
  return ''
}
const haut = async () => { await nextTick(); tete.value?.scrollIntoView({ block: 'start' }); tete.value?.querySelector('h1')?.focus({ preventScroll: true }) }
const reculer = () => { erreur.value = ''; pas.value--; haut() }
const suivre = async () => {
  if (enCours.value) return
  const e = controle()
  erreur.value = e ? x(`annoncer.${e}`) : ''
  if (e) return
  if (pas.value < 4) { pas.value++; return haut() }
  if (!useUserStore().isAuthenticated) { attente.value = { f: { ...toRaw(f) }, photo: photo.value }; compteRequis(); return }
  enCours.value = true
  try {
    const r = rencontre.value
    const corps = new FormData()
    corps.append('donnees', JSON.stringify({
      nature: genre.value, titre: f.titre || null, prenom: r ? null : f.prenom || null, nom: r ? null : f.nom || null, surnom: r ? null : f.surnom || null, lien: f.lien,
      portrait: r ? null : f.portrait, decor: f.decor || null, lieu: f.lieu || f.ville, ville: f.ville || null, pays: f.pays, annee_debut: f.debut ? +f.debut : null, annee_fin: f.fin ? +f.fin : null,
      mots: f.mots, comment: f.comment || null, detail: r ? null : f.detail || null, question: f.question, reponse: f.reponse || null, anonyme: f.anonyme, adulte: f.adulte,
    }))
    if (photo.value && !r) corps.append(photo.value.qui === 'moi' ? 'photo_moi' : 'photo', photo.value.fichier)
    const fait = await appel<{ slug?: string }>(id ? 'PUT' : 'POST', id ? `/avis/${id}` : '/avis', corps)
    dire(x(id ? 'annoncer.corrige' : 'annoncer.publie'))
    await navigateTo(fait?.slug ? `/retrouve-amis/public/${fait.slug}` : '/retrouve-amis/mes-recherches')
  }
  catch (err) { erreur.value = messageErreur(err) }
  finally { enCours.value = false }
}
const cle = computed(() => (rencontre.value ? 'r' : genre.value === 'merci' ? 'm' : 'c'))
const apercu = computed(() => ({
  nature: genre.value, nom: (rencontre.value ? f.titre : f.prenom || f.surnom || f.titre) || x('annoncer.son_nom'), lien: (f.lien || 'autres') as LienAvis, decor: f.decor || null,
  portrait: f.portrait, photo_floue_url: null, photo_moi_url: null,
}))
const ou = computed(() => [f.lieu, f.ville, nomPays(f.pays), annees(+f.debut || null, +f.fin || null)].filter(Boolean).join(', '))
useHead({ title: () => `${x('barre.annoncer')} | Afroconnect` })
</script>

<template>
  <div>
    <header ref="tete" class="hero terre bas-hero"><div class="w une">
      <div><ol class="pas"><li v-for="i in 4" :key="i" :class="{ fait: i < pas }" :aria-current="i === pas ? 'step' : undefined"><b>{{ i }}</b><span>{{ x(i === 2 && rencontre ? 'annoncer.p2r' : `annoncer.p${i}`) }}</span></li></ol>
        <h1 tabindex="-1">{{ x(`annoncer.${cle}${pas}`) }}</h1><p>{{ x(`annoncer.${cle}${pas}_t`) }}</p></div>
    </div></header>
    <div class="w s2 g g73">
      <form class="c form" novalidate @submit.prevent="suivre">
        <template v-if="pas === 1">
          <p v-if="d && nature !== 'recherche' && !id" class="av"><MarcheAzmIcone nom="check" /><span><b>{{ x(`annoncer.pret_${nature}`) }}</b> <NuxtLink class="l" :to="nature === 'merci' ? '/retrouve-amis/merci' : '/retrouve-amis/rencontres'">{{ x('annoncer.le_modifier') }}</NuxtLink></span></p>
          <fieldset v-else-if="nature === 'recherche'"><legend>{{ x('annoncer.qui_pour_vous') }}</legend>
            <div class="scenes"><button v-for="l in LIENS_AVIS.filter(l => l !== 'bienfaiteurs' || f.lien === 'bienfaiteurs')" :key="l" type="button" :aria-pressed="f.lien === l" @click="f.lien = l"><AfroconnectScene :nom="DECOR_LIEN[l]" /><span><b>{{ x(`liens.${l}`) }}</b><small>{{ x(`liens.${l}_t`) }}</small></span></button></div>
          </fieldset>
          <label v-if="rencontre" class="ch">{{ x('annoncer.detail_sourire') }}<input v-model="f.titre" maxlength="80" :placeholder="x('annoncer.ex_titre')"></label>
          <template v-else>
            <label v-if="genre === 'merci'" class="ch">{{ x('annoncer.comment_appeler') }}<input v-model="f.titre" maxlength="80" :placeholder="x('annoncer.ex_merci')"></label>
            <div class="g g2">
              <label class="ch">{{ x('annoncer.prenom') }}<input v-model="f.prenom" maxlength="60" :placeholder="x('annoncer.ex_prenom')"></label>
              <label class="ch">{{ x('annoncer.nom') }}<input v-model="f.nom" maxlength="60" :placeholder="x('annoncer.ex_nom')"><small>{{ x('annoncer.initiale') }}</small></label>
            </div>
            <label class="ch">{{ x('annoncer.surnom') }}<input v-model="f.surnom" maxlength="60" :placeholder="x('annoncer.ex_surnom')"></label>
          </template>
          <p v-if="rencontre" class="av"><AfroconnectIcone nom="bouclier" /><span>{{ x('annoncer.discrete') }}</span></p>
          <label class="coche"><input v-model="f.adulte" type="checkbox"><span>{{ x('annoncer.adulte') }}<br><small>{{ x('annoncer.enfant') }}</small></span></label>
        </template>

        <fieldset v-else-if="pas === 2 && rencontre"><legend>{{ x('annoncer.decor') }}</legend>
          <div class="scenes nues"><button v-for="s in DECORS_RENCONTRE" :key="s" type="button" :aria-pressed="f.decor === s" :aria-label="x(`decors.${s}`)" @click="f.decor = s"><AfroconnectScene :nom="s" /></button></div>
        </fieldset>
        <template v-else-if="pas === 2">
          <AfroconnectCompositeur v-model="f.portrait" />
          <div class="c pale"><h3>{{ x('annoncer.photo') }}</h3><p>{{ x('annoncer.photo_t') }}</p>
            <div class="rang s1"><label class="b">{{ x(photo ? 'annoncer.changer_photo' : 'annoncer.choisir_photo') }}<input type="file" accept="image/jpeg,image/png,image/webp" class="sr-only" @change="choisirPhoto"></label><button v-if="photo" type="button" class="l" @click="oter">{{ x('annoncer.retirer_photo') }}</button></div>
            <fieldset v-if="photo" class="s1"><legend>{{ x('annoncer.qui_photo') }}</legend><div class="puces"><button v-for="q in (['elle', 'moi'] as const)" :key="q" type="button" :aria-pressed="photo.qui === q" @click="photo.qui = q">{{ x(`annoncer.photo_${q}`) }}</button></div><p class="nt s1">{{ x(`annoncer.photo_${photo.qui}_t`) }}</p></fieldset>
          </div>
        </template>

        <template v-else-if="pas === 3">
          <label class="ch">{{ x('annoncer.lieu') }}<input v-model="f.lieu" maxlength="80" :placeholder="x('annoncer.ex_lieu')"><small>{{ x('annoncer.lieu_t') }}</small></label>
          <div class="g g2"><label class="ch">{{ x('annoncer.ville') }}<input v-model="f.ville" maxlength="80" :placeholder="x('annoncer.ex_ville')"></label><AfroconnectChoixPays v-model="f.pays" :libelle="x('annoncer.pays')" /></div>
          <div class="g g2">
            <label class="ch">{{ x(rencontre ? 'annoncer.annee' : 'annoncer.depuis') }}<input v-model="f.debut" inputmode="numeric" maxlength="4" placeholder="1994"><small>{{ x('annoncer.approx') }}</small></label>
            <label v-if="rencontre" class="ch">{{ x('annoncer.moment') }}<input v-model="f.comment" maxlength="80" :placeholder="x('annoncer.ex_moment')"></label>
            <label v-else class="ch">{{ x('annoncer.jusqua') }}<input v-model="f.fin" inputmode="numeric" maxlength="4" placeholder="1999"><small>{{ x('annoncer.une_annee') }}</small></label>
          </div>
        </template>

        <template v-else>
          <label class="ch">{{ x('annoncer.message') }}<textarea v-model="f.mots" rows="3" maxlength="300" :placeholder="x('annoncer.ex_message')" /></label>
          <AfroconnectDictee v-model="f.mots" :max="300" />
          <div v-if="!rencontre" class="g g2"><label class="ch">{{ x('annoncer.connait') }}<input v-model="f.comment" maxlength="80" :placeholder="x('annoncer.ex_connait')"><small>{{ x('commun.facultatif') }}</small></label><label class="ch">{{ x('annoncer.signe') }}<input v-model="f.detail" maxlength="80" :placeholder="x('annoncer.ex_signe')"><small>{{ x('commun.facultatif') }}</small></label></div>
          <div class="c pale"><h3>{{ x('annoncer.secrete') }}</h3><p>{{ x('annoncer.secrete_t') }}</p>
            <div class="g g2 s1"><label class="ch">{{ x('annoncer.question') }}<input v-model="f.question" maxlength="120" :placeholder="x('annoncer.ex_question')"></label><label class="ch">{{ x('annoncer.reponse') }}<input v-model="f.reponse" maxlength="80" autocomplete="off" :placeholder="id ? x('annoncer.reponse_gardee') : x('annoncer.ex_reponse')"></label></div></div>
          <label class="coche"><input v-model="f.anonyme" type="checkbox"><span>{{ x('annoncer.anonyme') }}<br><small>{{ x('annoncer.anonyme_t') }}</small></span></label>
        </template>

        <p v-if="erreur" class="er" role="alert">{{ erreur }}</p>
        <div class="rang"><button v-if="pas > 1" type="button" class="b" @click="reculer">{{ x('commun.retour') }}</button><button class="b p" :disabled="enCours">{{ enCours ? x('commun.envoi') : x(pas === 4 ? (id ? 'annoncer.enregistrer' : 'annoncer.lancer') : pas === 1 && rencontre ? 'annoncer.v1r' : `annoncer.v${pas}`) }}</button></div>
      </form>
      <aside class="apercu" aria-live="polite">
        <figure class="polaroid"><span v-if="photo && !rencontre" class="vis"><img :src="photo.url" :class="{ floue: photo.qui === 'elle' }" alt=""></span><AfroconnectVisage v-else :avis="apercu" muet /><figcaption>{{ apercu.nom }}</figcaption></figure>
        <p v-if="ou">{{ ou }}</p><p v-if="f.mots" class="mots">{{ x('commun.cite', { texte: f.mots }) }}</p>
        <p class="nt">{{ x('annoncer.apercu') }}</p>
      </aside>
    </div>
  </div>
</template>
