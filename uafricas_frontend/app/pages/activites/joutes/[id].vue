<script setup lang="ts">
/**
 * Une joute de la Bataille des alliances (feature 017, US7) : trois manches,
 * un défi chacune. Le membre choisit son camp à sa première réplique, publie
 * une réplique par manche (relue avant publication) et vote pour la meilleure.
 */
import type { Camp, JouteDetailAPI, MancheJouteAPI } from '~/composables/useAlliances'
import { REGLES_ALLIANCE, messageErreurAlliance } from '~/composables/useAlliances'
import { tempsRestant } from '~/composables/useJeuFil'

definePageMeta({ layout: false })

const route = useRoute()
const userStore = useUserStore()
const { obtenir, soumettre, voter, signaler } = useAlliances()

const joute = ref<JouteDetailAPI | null>(null)
const chargement = ref(true)
const erreur = ref('')
const message = ref('')
const envoi = ref(false)

// Formulaire de réplique (une manche à la fois).
const texte = ref('')
const campChoisi = ref<Camp | null>(null)
const audio = ref<File | null>(null)

useHead(() => ({ title: joute.value ? `${joute.value.joute.titre} | Bataille des alliances | AfricanS` : 'Bataille des alliances | AfricanS' }))

const charger = async () => {
  try {
    joute.value = await obtenir(route.params.id as string)
  }
  catch (e) {
    erreur.value = messageErreurAlliance(e)
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)

const peuple = (camp: Camp | string | null) =>
  !joute.value || !camp ? '' : camp === 'a' ? joute.value.alliance.peuple_a : joute.value.alliance.peuple_b

const manchePeutRecevoir = (m: MancheJouteAPI) =>
  m.etat === 'ouverte' && (!m.ma_replique || m.ma_replique.etat === 'rejetee')

const versConnexion = () => navigateTo({ path: '/login', query: { redirect: route.fullPath } })

const envoyer = async (m: MancheJouteAPI) => {
  if (!userStore.accessToken) return versConnexion()
  const camp = joute.value?.mon_camp ?? campChoisi.value
  if (!camp) {
    erreur.value = 'Choisissez votre camp avant d\'écrire votre réplique.'
    return
  }
  envoi.value = true
  erreur.value = ''
  try {
    await soumettre(joute.value!.joute.id, m.numero, texte.value, joute.value?.mon_camp ? null : camp, audio.value)
    texte.value = ''
    audio.value = null
    message.value = 'Réplique envoyée : elle sera publiée après relecture.'
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurAlliance(e)
  }
  finally {
    envoi.value = false
  }
}

const voterPour = async (m: MancheJouteAPI, repliqueId: string) => {
  if (!userStore.accessToken) return versConnexion()
  envoi.value = true
  erreur.value = ''
  try {
    const maj = await voter(joute.value!.joute.id, m.numero, repliqueId)
    if (maj) joute.value = maj
  }
  catch (e) {
    erreur.value = messageErreurAlliance(e)
  }
  finally {
    envoi.value = false
  }
}

const signalerReplique = async (id: string) => {
  if (!userStore.accessToken) return versConnexion()
  try {
    await signaler(id, 'hors du ton')
    message.value = 'Merci : la réplique sera examinée.'
  }
  catch (e) {
    erreur.value = messageErreurAlliance(e)
  }
}

const choisirAudio = (ev: Event) => {
  audio.value = (ev.target as HTMLInputElement).files?.[0] ?? null
}

const ISSUES: Record<string, string> = { egalite: 'Égalité', nulle: 'Manche nulle' }
const libelleIssue = (m: MancheJouteAPI) => !m.issue ? '' : ISSUES[m.issue] ?? `Gagnée par les ${peuple(m.issue)}`
const date = (iso: string) => new Date(iso).toLocaleString('fr-FR', { weekday: 'long', hour: '2-digit', minute: '2-digit' })
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Bataille des alliances', vers: '/activites/joutes' }, { libelle: joute?.joute.titre ?? 'Joute' }]"
      />
    </template>

    <div class="flex flex-col gap-6 pb-24">
      <div v-if="chargement" class="h-96 animate-pulse rounded-[10px] bg-af-bordure" />
      <p v-else-if="!joute" class="rounded-[10px] border border-af-bordure bg-af-surface px-5 py-8 text-center text-[15px]/[1.5] text-af-corps">
        {{ erreur || 'Cette joute est introuvable.' }}
      </p>

      <template v-else>
        <header class="flex flex-col gap-3 rounded-[10px] border border-af-bordure bg-af-surface p-5">
          <p class="flex items-center justify-center gap-4 text-center">
            <span class="flex-1 text-[20px]/[1.2] font-bold text-af-chocolat">{{ joute.alliance.peuple_a }}</span>
            <span class="text-[30px]/[1] font-bold tabular-nums text-af-encre">{{ joute.score.a }} – {{ joute.score.b }}</span>
            <span class="flex-1 text-[20px]/[1.2] font-bold text-af-vert">{{ joute.alliance.peuple_b }}</span>
          </p>
          <h1 class="text-center text-[18px]/[1.3] font-bold text-af-encre">{{ joute.joute.titre }}</h1>
          <p class="text-center text-[14px]/[1.5] text-af-corps">{{ joute.alliance.description }}</p>
          <p v-if="joute.close" class="text-center text-[14px]/[1.5] font-semibold text-af-chocolat">
            {{ joute.vainqueur ? `Victoire des ${peuple(joute.vainqueur)} !` : 'Match nul : l\'alliance tient bon.' }}
          </p>
          <p v-else-if="joute.mon_camp" class="text-center text-[13px]/[1.4] text-af-atone">
            Vous jouez pour les <strong :class="joute.mon_camp === 'a' ? 'text-af-chocolat' : 'text-af-vert'">{{ peuple(joute.mon_camp) }}</strong>.
          </p>
        </header>

        <details class="rounded-[10px] border border-af-bordure bg-af-surface p-4 text-[14px]/[1.5] text-af-corps">
          <summary class="cursor-pointer font-semibold text-af-encre">Les règles du ton</summary>
          <ul class="mt-2 list-disc space-y-1 pl-5">
            <li v-for="r in REGLES_ALLIANCE" :key="r">{{ r }}</li>
          </ul>
        </details>

        <p v-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>
        <p v-if="message" class="text-[14px]/[1.4] text-af-vert" role="status">{{ message }}</p>

        <section v-for="m in joute.manches" :key="m.numero" class="flex flex-col gap-3 rounded-[10px] border bg-af-surface p-4" :class="m.etat === 'ouverte' ? 'border-af-chocolat' : 'border-af-bordure'">
          <header class="flex flex-wrap items-baseline justify-between gap-2">
            <h2 class="text-[16px]/[1.4] font-bold text-af-encre">Manche {{ m.numero }}</h2>
            <span class="text-[12px]/[1.4] text-af-atone">
              <template v-if="m.etat === 'a_venir'">S'ouvre {{ date(m.ouverte_at) }}</template>
              <template v-else-if="m.etat === 'ouverte'">Encore {{ tempsRestant(m.echeance_at) }}</template>
              <template v-else>{{ libelleIssue(m) }}</template>
            </span>
          </header>
          <p class="rounded-lg bg-af-fond px-3 py-2 text-[15px]/[1.5] text-af-encre">{{ m.defi }}</p>

          <div v-if="m.repliques.length" class="grid gap-2 sm:grid-cols-2">
            <JeuRepliqueJoute
              v-for="r in m.repliques"
              :key="r.id"
              :replique="r"
              :peuple="peuple(r.camp)"
              :votable="m.etat === 'ouverte' && !m.mon_vote && r.auteur_id !== userStore.user?.id"
              :choisie="m.mon_vote === r.id"
              :signalable="r.auteur_id !== userStore.user?.id"
              :envoi="envoi"
              @voter="voterPour(m, $event)"
              @signaler="signalerReplique"
            />
          </div>
          <p v-else-if="m.etat !== 'a_venir'" class="text-[13px]/[1.4] text-af-atone">Aucune réplique publiée pour l'instant.</p>

          <p v-if="m.ma_replique && m.ma_replique.etat !== 'publiee'" class="rounded-lg px-3 py-2 text-[13px]/[1.5]" :class="m.ma_replique.etat === 'rejetee' ? 'bg-af-live/[0.06] text-af-live' : 'bg-af-fond text-af-corps'">
            Votre réplique « {{ m.ma_replique.texte }} » :
            <template v-if="m.ma_replique.etat === 'en_attente'">en attente de relecture.</template>
            <template v-else-if="m.ma_replique.etat === 'rejetee'">refusée ({{ m.ma_replique.motif_rejet }}). Vous pouvez en proposer une autre.</template>
            <template v-else>suspendue après des signalements.</template>
          </p>

          <!-- Formulaire de réplique -->
          <form v-if="manchePeutRecevoir(m)" class="flex flex-col gap-2 border-t border-af-bordure pt-3" @submit.prevent="envoyer(m)">
            <template v-if="!userStore.accessToken">
              <button type="button" class="w-fit text-[14px] font-semibold text-af-chocolat hover:underline" @click="versConnexion">
                Connectez-vous pour répondre au défi
              </button>
            </template>
            <template v-else>
              <fieldset v-if="!joute.mon_camp" class="flex flex-wrap items-center gap-2 text-[13px]/[1.4]">
                <legend class="mb-1 font-semibold text-af-encre">Votre camp, pour toute la joute :</legend>
                <label v-for="c in (['a', 'b'] as const)" :key="c" class="flex cursor-pointer items-center gap-2 rounded-full border px-3 py-1" :class="campChoisi === c ? 'border-af-chocolat bg-af-chocolat/10' : 'border-af-bordure'">
                  <input v-model="campChoisi" type="radio" name="camp" :value="c" class="accent-af-chocolat">
                  {{ peuple(c) }}
                </label>
              </fieldset>
              <textarea v-model="texte" maxlength="280" rows="2" required class="w-full rounded-lg border border-af-bordure bg-af-surface px-3 py-2 text-[14px]/[1.5] text-af-encre focus:border-af-chocolat focus:outline-none" placeholder="Votre réplique (280 caractères au plus)" />
              <div class="flex flex-wrap items-center justify-between gap-2">
                <label class="text-[12px]/[1.4] text-af-atone">
                  Audio de 30 s (facultatif) :
                  <input type="file" accept="audio/*" class="ml-1 text-[12px]" @change="choisirAudio">
                </label>
                <button type="submit" class="rounded-full bg-gradient-to-r from-af-orange to-af-chocolat px-4 py-1.5 text-[14px] font-semibold text-white disabled:opacity-60" :disabled="envoi || !texte.trim()">
                  Envoyer ma réplique
                </button>
              </div>
            </template>
          </form>
        </section>
      </template>
    </div>
  </NuxtLayout>
</template>
