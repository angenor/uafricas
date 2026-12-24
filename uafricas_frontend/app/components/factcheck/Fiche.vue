<script setup lang="ts">
/** « La preuve » : la vérité et sa source, ou un sujet de membre à déconstruire. */
import type { ArgumentSujet, Sujet, Verite } from '~/composables/useAfrofactcheck'

const props = defineProps<{ sujet: Sujet, verite?: Verite | null }>()
const emit = defineEmits<{ close: [], corriger: [] }>()
const { t } = useI18n()
const api = useAfrofactcheck()
const userStore = useUserStore()
const { image, credit, aller } = useEcranFactcheck()
const { exigerCompte } = useContexteFactcheck()
const site = (useRuntimeConfig().public.siteUrl as string) || 'https://www.africans-world.org'

const v = shallowRef<Verite | null>(props.verite ?? null)
const liste = ref<ArgumentSujet[]>([])
const argument = ref('')
const erreur = ref('')
const envoi = ref(false)
const signale = ref(false)
const img = computed(() => image(props.sujet, v.value))
const membre = computed(() => props.sujet.origine === 'membre')
const lien = computed(() => `${site}${URL_FACTCHECK}?sujet=${props.sujet.id}`)

onMounted(async () => {
  if (membre.value) liste.value = await api.arguments(props.sujet.id).catch(() => [])
})
async function faire(f: () => Promise<void>) {
  if (envoi.value || !exigerCompte()) return
  envoi.value = true
  erreur.value = ''
  try { await f() }
  catch (e) { erreur.value = messageErreur(e, t('factcheck.commun.erreur')) }
  finally { envoi.value = false }
}
const ajouter = () => faire(async () => {
  await api.ajouterArgument(props.sujet.id, argument.value.trim())
  argument.value = ''
  liste.value = await api.arguments(props.sujet.id)
})
const signaler = () => faire(async () => { await api.signaler(props.sujet.id); signale.value = true })
async function voirReponse() {
  erreur.value = ''
  try { v.value = await api.reponse(props.sujet.id) }
  catch (e) { erreur.value = messageErreur(e, t('factcheck.commun.erreur')) }
}
/** Un lien écrit par un membre ne s'ouvre qu'en https, sans rien transmettre. */
const morceaux = (texte: string) => texte.split(/(https:\/\/[^\s<>"]+)/).filter(Boolean)
</script>

<template>
  <AfricansModale :model-value="true" :titre="`« ${sujet.phrase} »`" ton="chocolat" @update:model-value="emit('close')">
    <div class="flex flex-col gap-4 text-[17px]/[1.45] text-af-encre">
      <div class="relative h-[210px] md:h-[250px]">
        <img :src="img.src" :alt="img.alt" class="size-full rounded object-cover">
        <FactcheckTampon v-if="v" :verdict="v.verdict" class="absolute start-4 bottom-4" />
        <span v-else-if="membre && sujet.etat !== 'publie'" class="absolute start-3 top-3 rounded-lg bg-af-surface px-3 py-0.5 text-[15px] font-bold">{{ $t(`factcheck.etat.${sujet.etat}`) }}</span>
      </div>

      <template v-if="v">
        <p><strong><bdi>{{ v.reponse }}</bdi></strong> <bdi>{{ v.detail }}</bdi></p>
        <p v-if="v.source_lien"><strong>{{ $t('factcheck.fiche.source') }}</strong> <a :href="v.source_lien" target="_blank" rel="noopener noreferrer nofollow" class="font-bold break-words text-af-chocolat underline">{{ v.source_nom || v.source_lien }}</a></p>
        <p v-else-if="v.source_nom"><strong>{{ $t('factcheck.fiche.source') }}</strong> {{ v.source_nom }}</p>
      </template>
      <template v-else>
        <p v-if="sujet.motif" class="rounded-lg bg-af-fond p-3">{{ $t('factcheck.fiche.motif') }} {{ sujet.motif }}</p>
        <p>{{ $t(membre ? 'factcheck.fiche.cachee' : 'factcheck.fiche.pas_vue') }}</p>
        <div class="flex flex-wrap gap-2.5">
          <FactcheckBouton v-if="sujet.vote_ouvert && sujet.facon === 'vote' && !sujet.a_moi" ton="plein" @click="emit('close'); aller({ vue: 'jeu', jeu: 'vote', sujet: sujet.id })">{{ $t('factcheck.fiche.voter') }}</FactcheckBouton>
          <FactcheckBouton v-if="sujet.a_moi && sujet.etat === 'corriger'" ton="plein" @click="emit('corriger')">{{ $t('factcheck.lancer.corriger') }}</FactcheckBouton>
          <FactcheckBouton v-if="!sujet.vote_ouvert || sujet.a_moi" @click="voirReponse">{{ $t('factcheck.fiche.voir') }}</FactcheckBouton>
        </div>
      </template>

      <section v-if="membre && sujet.etat === 'publie'" class="border-t border-af-bordure pt-3">
        <ul v-if="liste.length" class="mb-3 flex flex-col gap-2">
          <li v-for="a in liste" :key="a.id" class="rounded-lg bg-af-fond px-3.5 py-2.5">
            <strong>{{ a.auteur }}</strong><br>
            <template v-for="(m, i) in morceaux(a.texte)" :key="i"><a v-if="m.startsWith('https://')" :href="m" target="_blank" rel="noopener noreferrer nofollow ugc" class="break-all text-af-chocolat underline">{{ m }}</a><span v-else class="whitespace-pre-line">{{ m }}</span></template>
          </li>
        </ul>
        <form class="flex flex-col gap-2" @submit.prevent="ajouter">
          <label for="fc-argument" class="font-bold">{{ $t('factcheck.fiche.aidez') }}</label>
          <textarea id="fc-argument" v-model="argument" rows="2" maxlength="300" class="w-full rounded-lg border-2 border-af-chocolat/40 bg-af-surface px-3.5 py-2.5 focus-visible:border-af-chocolat" :placeholder="$t('factcheck.fiche.argument')" />
          <FactcheckBouton ton="plein" submit class="self-start" :disabled="envoi || argument.trim().length < 10">{{ $t('factcheck.fiche.ajouter') }}</FactcheckBouton>
        </form>
        <p v-if="sujet.facon && !['vote', 'arguments'].includes(sujet.facon)" class="mt-3 text-[16px] text-af-atone">{{ $t('factcheck.fiche.deviendra') }}</p>
      </section>

      <FactcheckReactions v-if="v && sujet.etat === 'publie'" :sujet="sujet.id" sans-titre />
      <p v-if="erreur" class="font-semibold text-af-faux" role="alert">{{ erreur }}</p>
      <div class="flex flex-wrap gap-2.5">
        <FactcheckPartager v-if="sujet.etat === 'publie'" :libelle="$t(membre ? 'factcheck.fiche.inviter' : 'factcheck.fiche.partager')" :texte="$t('factcheck.fiche.message', { phrase: sujet.phrase })" :url="lien" />
        <FactcheckBouton v-if="sujet.etat === 'publie' && !sujet.a_moi" :disabled="signale || envoi" @click="signaler">{{ $t(signale ? 'factcheck.fiche.merci' : 'factcheck.fiche.signaler') }}</FactcheckBouton>
      </div>
      <p v-if="!userStore.isAuthenticated && !signale" class="text-[14px] text-af-atone">{{ $t('factcheck.fiche.compte') }}</p>
      <p class="text-[14px] text-af-atone">{{ credit(img) }}</p>
    </div>
  </AfricansModale>
</template>
