<script setup lang="ts">
import type { Nouvelle, ReponseNouvelle } from '~/composables/useGoodways'
/**
 * « Ça tient ? » : ouvert par le lien signé du courriel (`cle`), sans se
 * reconnecter, ou depuis la cloche. Un clic dans le courriel suffit.
 */
const { t } = useI18n()
const api = useGoodways()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { lien, q, router, route, relireMoi } = useEcranGoodways()
const id = q('nouvelle')
const cle = q('cle')
const n = ref<Nouvelle | null>(null)
const etat = ref<'charge' | 'pret' | 'absent'>('charge')
const erreur = ref('')
const envoi = ref(false)
const raison = ref('')
const accord = ref(false)
const REPONSES: { r: ReponseNouvelle, d: string }[] = [{ r: 'oui', d: ICONES.oui }, { r: 'dur', d: ICONES.dur }, { r: 'stop', d: ICONES.stop }]

async function faire<T>(f: () => Promise<T>) {
  envoi.value = true
  erreur.value = ''
  try { return await f() }
  catch (e) { erreur.value = messageGoodways(e, t('goodways.commun.erreur')); return null }
  finally { envoi.value = false }
}
const repondre = async (r: ReponseNouvelle) => { const v = await faire(() => api.repondre(id.value!, r, cle.value)); if (v) { n.value = v; relireMoi() } }
const donner = async () => { const v = await faire(() => api.donnerRaison(id.value!, raison.value.trim(), n.value?.reponse === 'stop' && accord.value, cle.value)); if (v) n.value = v }
const arreter = async () => { const v = await faire(() => api.neplusDemander(id.value!, cle.value).then(() => true)); if (v && n.value) n.value.sans_courriel = true }

onMounted(async () => {
  if (!id.value) { etat.value = 'absent'; return }
  if (!cle.value && !userStore.isAuthenticated) return redirigerVersConnexion()
  n.value = await api.nouvelle(id.value, cle.value).catch(() => null)
  etat.value = n.value ? 'pret' : 'absent'
  if (!n.value) return
  const { reponse, arret, ...reste } = route.query
  const choix = REPONSES.find(x => x.r === reponse)?.r
  if (choix) await repondre(choix)
  if (arret) await arreter()
  // Recharger la page ne doit pas répondre une seconde fois.
  if (reponse || arret) router.replace({ path: route.path, query: reste })
})
</script>

<template>
  <GoodwaysVide v-if="!n" :charge="etat === 'charge'" />
  <div v-else class="mx-auto max-w-[1280px] px-4 pb-10 md:px-8">
    <GoodwaysRetour :to="lien('accueil')" />
    <section class="mx-auto flex max-w-[760px] flex-col gap-5 rounded-lg border border-af-bordure bg-af-surface px-4 pt-[26px] pb-7 md:px-9">
      <p class="font-bold text-af-chocolat">{{ t('goodways.suivi.apres', { n: n.echeance }) }}</p>
      <h1 class="-mt-3.5 text-[28px] leading-[1.12] md:text-4xl">{{ t('goodways.suivi.question', { ville: n.ville }) }}</h1>
      <GoodwaysRappel :p="n.pratique" />
      <div class="grid grid-cols-3 gap-3" role="group" :aria-label="t('goodways.suivi.reponse')">
        <button v-for="x in REPONSES" :key="x.r" type="button" :disabled="envoi" :aria-pressed="n.reponse === x.r" class="flex min-h-[118px] flex-col items-center justify-center gap-2 rounded-lg border-2 border-af-bordure bg-af-surface px-1.5 py-3 leading-[1.15] hover:border-af-chocolat aria-pressed:border-af-chocolat aria-pressed:bg-af-sable md:min-h-[138px]" @click="repondre(x.r)"><GoodwaysIcone :d="x.d" :taille="46" :trait="1.5" class="text-af-chocolat" /><b class="font-(family-name:--font-af-titre) text-base font-normal md:text-lg">{{ t(`goodways.suivi.${x.r}`) }}</b></button>
      </div>
      <template v-if="n.reponse">
        <p v-if="n.reponse === 'oui'" class="font-bold text-af-vert" aria-live="polite">{{ t('goodways.suivi.branche') }}</p>
        <p v-if="n.raison_donnee" class="text-lg font-bold" aria-live="polite">{{ t('goodways.suivi.merci') }}</p>
        <form v-else class="flex flex-col gap-3" @submit.prevent="donner">
          <label for="gw-pourquoi" class="font-(family-name:--font-af-titre) text-[22px] leading-tight">{{ t(`goodways.suivi.demande_${n.reponse}`) }}</label>
          <textarea id="gw-pourquoi" v-model="raison" maxlength="300" rows="3" :placeholder="t(`goodways.suivi.ex_${n.reponse}`)" class="min-h-24 w-full rounded-lg border border-af-bordure bg-af-surface px-4 py-2.5 text-lg focus:border-af-chocolat" />
          <label v-if="n.reponse === 'stop'" class="flex min-h-11 items-center gap-3"><input v-model="accord" type="checkbox" class="size-5 shrink-0 accent-af-chocolat">{{ t('goodways.suivi.accord') }}</label>
          <GoodwaysBouton plein type="submit" :inactif="envoi || raison.trim().length < 3" class="min-h-14 !text-lg">{{ t('goodways.suivi.donner') }}</GoodwaysBouton>
        </form>
      </template>
      <p v-if="erreur" role="alert" class="font-bold text-af-faux">{{ erreur }}</p>
      <p v-if="n.sans_courriel" class="text-sm text-af-atone" aria-live="polite">{{ t('goodways.suivi.arrete') }}</p>
      <button v-else type="button" :disabled="envoi" class="min-h-11 self-start text-sm text-af-chocolat underline" @click="arreter">{{ t('goodways.suivi.arreter') }}</button>
    </section>
  </div>
</template>
