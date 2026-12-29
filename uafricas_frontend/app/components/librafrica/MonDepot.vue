<script setup lang="ts">
/** Ma preuve de dépôt, et tout ce que je peux encore décider. Le serveur ne la montre qu'à l'auteur. */
import type { DepotLibrafrica, TexteAccord } from '~/composables/useDepotLibrafrica'
import type { FicheLibrafrica } from '~/composables/useLibrafrica'

const props = defineProps<{ numero: string, merci?: boolean }>()
const { t } = useI18n()
const { formaterDateHeure } = useFormatLocale()
const userStore = useUserStore()
const { redirigerVersConnexion, initAuth } = useAuth()
const { lireDepot, lireAccord, changerChoix, ecrireResume, renvoyerCode, confirmer, renvoyerInvitation, retirer, messageErreur, langue } = useDepotLibrafrica()
const { chargerFiche, nomLieu, adresse, classement, lien } = useLibrafrica()

const depot = shallowRef<DepotLibrafrica | null>(null)
const fiche = shallowRef<FicheLibrafrica | null>(null)
const etat = ref<'charge' | 'pret' | 'absent' | 'erreur'>('charge')
const erreur = ref('')
const message = ref('')
const enCours = ref(false)

const plis = reactive({ choix: false, resume: false, retrait: false })
const choix = ref(choixVides())
const resume = ref(resumeVide())
const nom = ref('')
const accepte = ref(false)
const accord = shallowRef<TexteAccord | null>(null)

async function charger() {
  try {
    const x = await lireDepot(props.numero)
    depot.value = x
    choix.value = { ...x.choix, lecteurs: [...x.choix.lecteurs], usages: [...x.choix.usages] }
    resume.value = {
      probleme: x.resume.probleme ?? '', trouve: x.resume.trouve ?? '', en_faire: x.resume.en_faire ?? '', limite: x.resume.limite ?? '',
      metiers: x.resume.metiers.map(m => ({ ...m })),
    }
    nom.value = x.nom
    fiche.value = x.en_ligne ? await chargerFiche(x.ref).catch(() => null) : null
    etat.value = 'pret'
  }
  catch (e) { etat.value = (e as { status?: number }).status === 404 ? 'absent' : 'erreur' }
}
onMounted(async () => {
  await initAuth()
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  await charger()
})

const vivant = computed(() => !!depot.value && !depot.value.remplace && !depot.value.retire)
const feminin = computed(() => classement.value?.types.find(x => x.cle === fiche.value?.type)?.feminin)
const pays = computed(() => fiche.value?.territoires[0]?.toLowerCase() ?? '')
const voyage = computed(() => (fiche.value?.garde_a && pays.value ? [{ cle: 'moi', de: fiche.value.garde_a, pays: pays.value.toUpperCase() }] : []))
const zone = computed(() => (pays.value !== 'ht' && pays.value in AFRIQUE_LIBRAFRICA ? 'af' : pays.value in AMERIQUES_LIBRAFRICA ? 'am' : null))
const statuts = computed(() => {
  const d = depot.value
  if (!d) return []
  const signes = d.coauteurs.filter(c => c.reponse === 'oui').length
  return [
    { cle: 'signe', nom: 'signe', fait: true, texte: '' },
    { cle: 'courriel', nom: d.courriel_confirme ? 'courriel_fait' : 'courriel', fait: d.courriel_confirme, texte: d.courriel_confirme ? d.courriel : t('librafrica.depot.suivi.courriel_texte', { courriel: d.courriel }) },
    ...(d.qui === 'ensemble' ? [{ cle: 'coauteurs', nom: 'coauteurs', fait: signes === d.coauteurs.length, texte: signes === d.coauteurs.length ? '' : t('librafrica.depot.suivi.coauteurs_texte') }] : []),
    { cle: 'ligne', nom: 'ligne', fait: d.en_regle && d.en_ligne, texte: t('librafrica.depot.suivi.ligne_texte') },
  ]
})

const oublier = () => clearNuxtData(cle => cle.startsWith('librafrica-'))
async function faire(action: () => Promise<unknown>, dit: string) {
  erreur.value = message.value = ''
  enCours.value = true
  try { await action(); message.value = t(dit); oublier(); await charger() }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const code = ref('')

// Changer ses choix, c'est signer un nouvel accord : il a son propre numéro.
watch([() => plis.choix, langue], async ([ouvert]) => {
  if (!ouvert || !depot.value) return
  accepte.value = false
  try { accord.value = await lireAccord({ ensemble: depot.value.qui === 'ensemble', commandee: depot.value.commandee, langue: langue.value }) }
  catch (e) { erreur.value = messageErreur(e) }
})
async function signer() {
  if (!accord.value || !depot.value) return
  erreur.value = ''
  if (!accepte.value) { erreur.value = t('librafrica.depot.erreurs.accord'); return }
  enCours.value = true
  try {
    const { numero } = await changerChoix(props.numero, { ...choix.value, nom: nom.value, courriel: depot.value.courriel, accord: true, version: accord.value.version, langue: accord.value.langue })
    oublier()
    await navigateTo({ path: '/bibliotheque/numerique', query: { depot: numero } }, { replace: true })
  }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const sur = ref(false)
const envoi = ref(false)
</script>

<template>
  <div class="mx-auto w-full max-w-[960px] px-4 pt-10 pb-16 md:px-6 md:pt-[50px]">
    <div v-if="etat === 'charge'" class="h-[360px] rounded-lg bg-af-bordure" aria-hidden="true" />
    <h1 v-else-if="etat !== 'pret' || !depot" class="font-(family-name:--font-af-titre) text-[32px] leading-tight text-af-chocolat-fonce">{{ t(etat === 'absent' ? 'librafrica.depot.absent' : 'librafrica.erreur') }}</h1>
    <template v-else>
      <header class="text-center">
        <h1 class="font-(family-name:--font-af-titre) text-[clamp(34px,5vw,56px)] leading-tight text-af-chocolat-fonce">{{ merci ? t(feminin ? 'librafrica.depot.revenue' : 'librafrica.depot.revenu') : t('librafrica.depot.mon_depot') }}</h1>
        <div v-if="merci && fiche && zone" class="pointer-events-none mx-auto my-[26px] max-w-[620px] overflow-hidden rounded-lg border border-af-bordure p-1.5" aria-hidden="true" inert><LibrafricaCarte :zone="zone" :choix="fiche.territoires[0]" :voyages="voyage" actif="moi" /></div>
        <p class="mt-2 text-[20px] font-semibold">{{ depot.titre }}</p>
        <p v-if="fiche" class="text-[20px] text-af-atone">{{ nomLieu(fiche) }}</p>
        <div v-if="fiche" class="mt-5 flex flex-wrap justify-center gap-3">
          <NuxtLink :to="lien(fiche)" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.depot.voir_fiche') }}</NuxtLink>
          <button type="button" :class="BOUTON_LIBRAFRICA" @click="envoi = true">{{ t('librafrica.depot.envoyer_lien') }}</button>
        </div>
        <div v-if="merci" class="mt-[34px] flex flex-wrap items-center justify-center gap-x-5 gap-y-3"><LibrafricaDepotVisages /><p class="font-(family-name:--font-af-titre) text-[25px] text-af-chocolat-fonce">{{ t('librafrica.depot.merci') }}</p></div>
      </header>

      <section class="mx-auto mt-9 max-w-[760px] rounded-lg border border-af-bordure bg-af-surface px-4 py-[26px] md:px-[30px]">
        <h2 class="mb-2.5 font-(family-name:--font-af-titre) text-[27px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.depot.preuve') }}</h2>
        <p v-if="!vivant" class="mb-3 rounded bg-af-sable px-3.5 py-2.5 font-semibold">{{ t(depot.retire ? 'librafrica.depot.etat_retire' : 'librafrica.depot.etat_remplace') }}</p>
        <dl>
          <div v-for="[a, b] in [['numero', depot.numero], ['date', formaterDateHeure(depot.signe_le)], ['empreinte', depot.empreinte]] as const" :key="a" class="grid gap-x-3.5 border-b border-af-bordure py-2 md:grid-cols-[190px_minmax(0,1fr)]"><dt class="text-af-atone">{{ t(`librafrica.depot.${a}`) }}</dt><dd class="[overflow-wrap:anywhere]" :class="a === 'empreinte' ? 'font-mono text-[15px]' : 'font-semibold'">{{ b }}</dd></div>
        </dl>
        <ol v-if="vivant" class="mt-5">
          <li v-for="(s, i) in statuts" :key="s.cle" class="relative ps-10 pb-6">
            <span class="absolute start-0 top-px z-[1] size-6 rounded-full border-2 border-af-chocolat" :class="s.fait ? 'bg-af-chocolat' : 'bg-af-fond'" aria-hidden="true" />
            <span v-if="i < statuts.length - 1" class="absolute start-[11px] top-6 -bottom-1 border-s-2 border-dotted border-af-chocolat" aria-hidden="true" />
            <b class="font-semibold">{{ t(`librafrica.depot.suivi.${s.nom}`) }}</b><span class="sr-only"> {{ t(s.fait ? 'librafrica.depot.suivi.fait' : 'librafrica.depot.suivi.attente') }}</span>
            <small v-if="s.texte" class="block text-[16px] text-af-atone [overflow-wrap:anywhere]">{{ s.texte }}</small>
            <form v-if="s.cle === 'courriel' && !s.fait" class="mt-2.5 flex flex-wrap items-end gap-2.5" @submit.prevent="faire(() => confirmer(numero, code), 'librafrica.depot.courriel_confirme')">
              <label class="font-semibold">{{ t('librafrica.depot.code') }}<input v-model="code" inputmode="numeric" maxlength="6" autocomplete="one-time-code" dir="ltr" class="mt-1 block min-h-[46px] w-36 rounded border border-af-atone-2 bg-af-surface px-3 text-[20px] tracking-[.2em]"></label>
              <button :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours || code.length !== 6">{{ t('librafrica.depot.confirmer') }}</button>
              <button type="button" class="min-h-[46px] font-semibold text-af-chocolat underline underline-offset-4" :disabled="enCours" @click="faire(() => renvoyerCode(numero), 'librafrica.depot.code_parti')">{{ t('librafrica.depot.code_renvoyer') }}</button>
            </form>
            <ul v-if="s.cle === 'coauteurs'" class="mt-1">
              <li v-for="c in depot.coauteurs" :key="c.id" class="flex min-h-11 flex-wrap items-center gap-x-3"><span class="[overflow-wrap:anywhere]">{{ c.nom ?? c.courriel }}</span><span class="font-semibold" :class="c.reponse === 'oui' ? 'text-af-vert' : c.reponse === 'non' ? 'text-af-faux' : 'text-af-atone'">{{ t(`librafrica.depot.reponse.${c.reponse ?? 'attente'}`) }}</span><button v-if="c.renvoi" type="button" class="min-h-11 text-af-chocolat underline underline-offset-4" :disabled="enCours" @click="faire(() => renvoyerInvitation(numero, c.id), 'librafrica.depot.invitation_partie')">{{ t('librafrica.depot.renvoyer') }}</button></li>
            </ul>
          </li>
        </ol>
        <p v-if="message" role="status" class="my-2 font-semibold text-af-vert">{{ message }}</p>
        <p v-if="erreur && !plis.choix" role="alert" class="my-2 font-semibold text-af-faux">{{ erreur }}</p>
        <div class="mt-3 flex flex-wrap gap-3">
          <NuxtLink :to="{ path: '/bibliotheque/numerique', query: { accord: depot.numero } }" :class="BOUTON_LIBRAFRICA">{{ t('librafrica.depot.voir_accord') }}</NuxtLink>
          <NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'contributions' } }" :class="BOUTON_LIBRAFRICA">{{ t('librafrica.contributions.titre') }}</NuxtLink>
        </div>
      </section>

      <div v-if="vivant" class="mx-auto mt-5 max-w-[760px]">
        <LibrafricaDepotPli v-model="plis.resume" :titre="t(depot.resume.probleme ? 'librafrica.depot.changer_resume' : 'librafrica.depot.ecrire_resume')" :texte="t('librafrica.depot.resume_quoi')">
          <LibrafricaDepotResume v-if="plis.resume" v-model="resume" :sorte="fiche?.rayon === 'oeuvre' ? 'oeuvre' : depot.commandee ? 'commande' : 'travail'" />
          <button type="button" class="mt-5" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="faire(() => ecrireResume(numero, resume), 'librafrica.depot.resume_garde')">{{ t('commun.actions.enregistrer') }}</button>
        </LibrafricaDepotPli>
        <LibrafricaDepotPli v-if="!depot.papier" v-model="plis.choix" :titre="t('librafrica.depot.changer_choix')" :texte="t('librafrica.depot.changer_choix_texte')">
          <template v-if="plis.choix && accord">
            <LibrafricaDepotChoix v-model="choix" :forme="depot.forme" />
            <p v-if="depot.qui === 'ensemble'" class="mb-4 border-s-4 border-af-or ps-3.5">{{ t('librafrica.depot.resigner') }}</p>
            <LibrafricaDepotClauses v-model="accepte" :clauses="accord.clauses" />
            <label class="mb-5" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.depot.nom_complet') }} <small class="font-af text-[16px]">{{ t('librafrica.depot.vaut_signature') }}</small><input v-model="nom" maxlength="160" autocomplete="name" :class="CHAMP_LIBRAFRICA"></label>
            <p v-if="erreur" role="alert" class="mb-3 font-semibold text-af-faux">{{ erreur }}</p>
            <button type="button" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours" @click="signer">{{ t('librafrica.depot.signer_choix') }}</button>
          </template>
        </LibrafricaDepotPli>
        <LibrafricaDepotPli v-model="plis.retrait" :titre="t('librafrica.depot.retirer')" :texte="t('librafrica.depot.retirer_texte')">
          <p class="mb-4">{{ t('librafrica.depot.retirer_detail') }}</p>
          <label class="mb-4 flex items-center gap-3 font-semibold"><input v-model="sur" type="checkbox" class="size-5 accent-af-chocolat">{{ t('librafrica.depot.retirer_sur') }}</label>
          <button type="button" :class="BOUTON_LIBRAFRICA" :disabled="enCours || !sur" @click="faire(() => retirer(depot!.livre_id), 'librafrica.depot.retire')">{{ t('librafrica.depot.retirer') }}</button>
        </LibrafricaDepotPli>
      </div>
      <AfricansModalePartage v-if="fiche" :is-open="envoi" :titre="t('librafrica.depot.envoyer_lien')" :texte-partage="depot.titre" :url="adresse(fiche)" sans-mur @close="envoi = false">{{ depot.titre }}</AfricansModalePartage>
    </template>
  </div>
</template>
