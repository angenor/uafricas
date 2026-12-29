<script setup lang="ts">
/** « La seconde soutenance » : préparer l'invitation, ou suivre une rencontre (`?rencontre=`). */
import type { FicheLibrafrica } from '~/composables/useLibrafrica'
import type { InvitationLibrafrica } from '~/composables/useRencontreLibrafrica'

const { t } = useI18n()
const route = useRoute()
const { chargerFiche, ce } = useLibrafrica()
const { inviter } = useRencontreLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const lu = (c: string) => (typeof route.query[c] === 'string' ? route.query[c] as string : '')
const suivie = computed(() => lu('rencontre'))
const reference = computed(() => lu('cote') || lu('titre'))
const { data: fiche } = useAsyncData('librafrica-seconde', async (): Promise<FicheLibrafrica | null> => (reference.value ? await chargerFiche(reference.value).catch(() => null) : null), { watch: [reference] })

const PUBLICS = ['mairie', 'admin', 'dev', 'prof', 'etu', 'asso', 'entre', 'presse'] as const
const f = reactive({ lieu: '', mode: '' as InvitationLibrafrica['mode'], publics: [] as string[], titres: [] as string[], noms: '', jour: '', heure: '18:00' })
watch(reference, () => { f.titres = [] })
/** Les auteurs de travaux sur le même sujet. */
const voisins = computed(() => [...new Map((fiche.value?.cousins ?? []).filter(c => c.auteurs && c.auteurs !== fiche.value?.auteurs).map(c => [c.auteurs!, c.ref])).entries()].map(([nom, ref]) => ({ nom, ref })))
const noms = computed(() => f.noms.split(/[\n,;]+/).map(x => x.trim()).filter(Boolean))
const invites = computed(() => [...voisins.value.filter(v => f.titres.includes(v.ref)).map(v => v.nom), ...noms.value])
const debut = computed(() => dateRencontre(f.jour, f.heure))
const basculer = (l: string[], x: string) => { const i = l.indexOf(x); if (i < 0) l.push(x); else l.splice(i, 1) }
const manque = computed(() => (!f.lieu.trim() ? 'lieu' : !f.mode ? (f.publics.length ? 'mode' : 'deux') : f.publics.length ? '' : 'public'))
const erreur = ref('')
const enCours = ref(false)
async function envoyer() {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  if (!fiche.value || manque.value) return
  erreur.value = ''
  enCours.value = true
  try {
    const r = await inviter(fiche.value.id, { lieu: f.lieu, mode: f.mode, publics: f.publics, debut: debut.value, titres: f.titres, noms: noms.value, lecture: lu('lecture') || null })
    await navigateTo({ path: route.path, query: { vue: 'seconde', rencontre: r.id } })
  }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
useHead({ title: () => `${t('librafrica.activites.nom.seconde')} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.activites.texte.seconde') })
const BLOC = 'rounded-lg border border-af-bordure bg-af-surface px-4 py-6 md:px-[30px] md:py-7'
const H2 = 'mb-3 font-(family-name:--font-af-titre) text-[27px] leading-tight text-af-chocolat-fonce md:text-[30px]'
const PUCE = 'inline-flex min-h-11 items-center gap-2 rounded-full border px-4 py-1.5 font-semibold'
const puce = (actif: boolean) => (actif ? 'border-af-chocolat bg-af-chocolat text-af-surface' : 'border-af-bordure bg-af-surface hover:border-af-chocolat')
</script>

<template>
  <LibrafricaEnTete cle="seconde" etapes :titre="t('librafrica.activites.nom.seconde')" :texte="suivie ? undefined : fiche ? t('librafrica.seconde.texte', { ce: ce(fiche) }) : t('librafrica.activites.texte.seconde')">
    <LibrafricaRencontre v-if="suivie" :id="suivie" :key="suivie" />
    <LibrafricaChoisirTitre v-else-if="!fiche" vue="seconde" />
    <form v-else novalidate class="grid grid-cols-[minmax(0,1fr)] items-start gap-7 lg:grid-cols-[minmax(0,1fr)_400px]" @submit.prevent="envoyer">
      <div class="grid grid-cols-[minmax(0,1fr)] gap-5">
        <section :class="BLOC">
          <h2 :class="H2">{{ t('librafrica.seconde.qui_comment') }}</h2>
          <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.seconde.localite') }}<input v-model="f.lieu" maxlength="120" autocomplete="organization" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.seconde.localite_place')"></label>
          <div class="mt-[18px] grid gap-2.5 md:grid-cols-3" role="group" :aria-label="t('librafrica.seconde.qui_comment')">
            <button v-for="m in MODES_RENCONTRE" :key="m" type="button" :aria-pressed="f.mode === m" class="group grid grid-cols-[38px_minmax(0,1fr)] items-center gap-x-3.5 rounded-lg border-2 border-transparent bg-af-fond p-4 text-start hover:border-af-atone-2 aria-pressed:border-af-or aria-pressed:bg-af-or md:grid-cols-1 md:content-start md:gap-y-2" @click="f.mode = m">
              <LibrafricaIcone :nom="`mode-${m}`" class="box-content row-span-2 size-[22px] rounded-full bg-af-surface p-2 text-af-chocolat md:row-span-1" />
              <span><b class="block font-(family-name:--font-af-titre) text-[20px] leading-tight font-normal text-af-chocolat-fonce">{{ t(`librafrica.seconde.mode.${m}`) }}</b><small class="mt-0.5 block text-[15px] leading-[1.35] text-af-atone group-aria-pressed:text-af-chocolat-fonce">{{ t(`librafrica.seconde.mode_texte.${m}`) }}</small></span>
            </button>
          </div>
        </section>
        <section :class="BLOC">
          <h2 :class="H2">{{ t('librafrica.seconde.qui_autre') }}</h2>
          <p class="mb-4">{{ t('librafrica.seconde.deja') }}</p>
          <template v-if="voisins.length">
            <div class="flex flex-wrap gap-2"><button v-for="v in voisins" :key="v.ref" type="button" :aria-pressed="f.titres.includes(v.ref)" :class="[PUCE, puce(f.titres.includes(v.ref))]" @click="basculer(f.titres, v.ref)"><i class="-ms-2 grid size-[30px] place-items-center rounded-full bg-af-or text-[13px] font-semibold text-af-chocolat-fonce not-italic" aria-hidden="true">{{ initialesAuteur(v.nom) }}</i>{{ v.nom }}</button></div>
            <p class="mt-2.5 mb-4 text-af-atone">{{ t('librafrica.seconde.meme_sujet') }}</p>
          </template>
          <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.seconde.autres') }}<input v-model="f.noms" maxlength="400" autocomplete="off" :class="CHAMP_LIBRAFRICA" :placeholder="t('librafrica.seconde.autres_place')"></label>
          <p v-if="noms.length" class="mt-2.5 text-af-atone">{{ t('librafrica.seconde.autres_note') }}</p>
        </section>
        <section :class="BLOC">
          <h2 :class="H2">{{ t('librafrica.seconde.devant') }}</h2>
          <div class="flex flex-wrap gap-2" role="group" :aria-label="t('librafrica.seconde.devant')"><button v-for="p in PUBLICS" :key="p" type="button" :aria-pressed="f.publics.includes(p)" :class="[PUCE, puce(f.publics.includes(p))]" @click="basculer(f.publics, p)"><LibrafricaIcone :nom="p" class="size-5" />{{ t(`librafrica.activites.profil.${p}`) }}</button></div>
          <div class="mt-5 grid gap-[18px] md:grid-cols-2"><label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.seconde.jour') }}<input v-model="f.jour" type="date" :class="CHAMP_LIBRAFRICA"></label><label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.seconde.heure') }}<input v-model="f.heure" type="time" :class="CHAMP_LIBRAFRICA"></label></div>
        </section>
      </div>
      <aside class="max-w-[520px] lg:sticky lg:top-[180px]">
        <LibrafricaBillet :titre="fiche" :lieu="f.lieu" :mode="f.mode" :debut="debut" :invites="invites" :publics="f.publics" />
        <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>
        <button class="mt-4 w-full" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours || !!manque">{{ t('librafrica.seconde.envoyer') }}</button>
        <p class="mt-1.5 text-af-atone">{{ t(manque ? `librafrica.seconde.manque.${manque}` : 'librafrica.seconde.rien_avant') }}</p>
        <NuxtLink :to="{ path: route.path, query: { vue: 'seconde' } }" class="mt-1 inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4">{{ t('librafrica.activites.autre_titre') }}</NuxtLink>
      </aside>
    </form>
  </LibrafricaEnTete>
</template>
