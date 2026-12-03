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
const reglesOuvertes = ref(false)
/** La manche qui se joue : mise en grand, les autres repliées en une ligne. */
const mancheOuverte = computed(() => joute.value?.manches.find(m => m.etat === 'ouverte') ?? null)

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

    <template #rail>
      <JeuRailAffrontements
        actuel="/activites/joutes"
        :astuces="['Choisissez votre camp : il vaut pour toute la joute.', 'Une réplique par manche, relue avant publication.', 'La réplique la plus votée fait gagner la manche à son camp.']"
      />
    </template>

    <div class="flex flex-col gap-6 pb-24">
      <div v-if="chargement" class="h-96 animate-pulse rounded-[22px] bg-af-bordure" />
      <JeuEtatVide v-else-if="!joute" :titre="erreur || 'Cette joute est introuvable.'">
        <JeuBoutonJeu variante="contour" icone="fa-solid fa-feather" vers="/activites/joutes">Toutes les joutes</JeuBoutonJeu>
      </JeuEtatVide>

      <template v-else>
        <!-- Le face-à-face : deux équipes, un score, la manche qui se joue. -->
        <header class="relative isolate overflow-hidden rounded-[22px] bg-[#14131C] text-white">
          <div class="absolute inset-0 -z-10 bg-linear-to-r from-af-chocolat/85 via-[#14131C]/70 to-af-vert/85" aria-hidden="true" />
          <button
            type="button"
            class="absolute top-3 right-3 inline-flex items-center gap-1.5 rounded-full bg-white/15 px-3 py-1 text-[12px] font-bold ring-1 ring-white/25 hover:bg-white/25"
            @click="reglesOuvertes = true"
          >
            <font-awesome-icon icon="fa-solid fa-circle-question" /> Règles du ton
          </button>
          <div class="grid grid-cols-[1fr_auto_1fr] items-center gap-3 px-4 pt-12 pb-6 sm:px-8">
            <div v-for="c in (['a', 'b'] as const)" :key="c" class="flex flex-col items-center gap-2 text-center" :class="c === 'b' ? 'order-3' : 'order-1'">
              <span
                class="grid size-16 place-items-center rounded-[18px] border-[3px] border-white text-[26px] font-extrabold shadow-[0_5px_0_rgb(0_0_0/0.35)] sm:size-20 sm:text-[32px]"
                :class="c === 'a' ? 'bg-af-chocolat' : 'bg-af-vert'"
                aria-hidden="true"
              >{{ peuple(c).charAt(0) }}</span>
              <span class="text-[17px]/[1.2] font-extrabold sm:text-[20px]">{{ peuple(c) }}</span>
              <span v-if="joute.mon_camp === c" class="rounded-full bg-white px-2.5 py-0.5 text-[11px] font-extrabold text-af-encre">Votre camp</span>
            </div>
            <div class="order-2 flex flex-col items-center">
              <span class="text-[44px]/[1] font-extrabold tabular-nums sm:text-[56px]/[1]">{{ joute.score.a }} – {{ joute.score.b }}</span>
              <span class="mt-1 text-[11px] font-bold tracking-[0.08em] uppercase opacity-80">
                <template v-if="joute.close">Terminée</template>
                <template v-else-if="mancheOuverte">Manche {{ mancheOuverte.numero }} · {{ tempsRestant(mancheOuverte.echeance_at) }}</template>
                <template v-else>Manches à venir</template>
              </span>
            </div>
          </div>
          <p v-if="joute.close" class="bg-black/25 px-4 py-2.5 text-center text-[15px] font-extrabold">
            <font-awesome-icon icon="fa-solid fa-trophy" class="text-af-or" />
            {{ joute.vainqueur ? `Victoire des ${peuple(joute.vainqueur)} !` : 'Match nul : l\'alliance tient bon.' }}
          </p>
        </header>

        <p v-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>
        <p v-if="message" class="text-[14px]/[1.4] font-semibold text-af-vert" role="status">{{ message }}</p>

        <!-- Choisir son camp : deux gros boutons à ses couleurs, avant d'écrire. -->
        <section v-if="mancheOuverte && manchePeutRecevoir(mancheOuverte) && userStore.accessToken && !joute.mon_camp" class="flex flex-col gap-2" aria-labelledby="titre-camp">
          <h2 id="titre-camp" class="text-[17px] font-extrabold text-af-encre">Dans quel camp êtes-vous ?</h2>
          <div class="grid grid-cols-2 gap-3">
            <button
              v-for="c in (['a', 'b'] as const)"
              :key="c"
              type="button"
              class="rounded-[16px] px-4 py-4 text-[16px] font-extrabold text-white transition active:translate-y-1"
              :class="[
                c === 'a' ? 'bg-af-chocolat shadow-[0_5px_0_#6e300f]' : 'bg-af-vert shadow-[0_5px_0_#0f5a0f]',
                campChoisi && campChoisi !== c ? 'opacity-45' : '',
                campChoisi === c ? 'ring-4 ring-af-or ring-offset-2' : '',
              ]"
              :aria-pressed="campChoisi === c"
              @click="campChoisi = c"
            >
              Je suis {{ peuple(c) }}
            </button>
          </div>
          <p class="text-[12.5px] text-af-atone">Votre camp vaut pour toute la joute.</p>
        </section>

        <!-- Les manches : celle qui se joue en grand, les autres en une ligne. -->
        <template v-for="m in joute.manches" :key="m.numero">
          <section v-if="m.etat === 'ouverte'" class="flex flex-col gap-4 rounded-[20px] border-2 border-af-orange/50 bg-af-surface p-4 shadow-[0_6px_0_rgb(0_0_0/0.06)] sm:p-5" :aria-label="`Manche ${m.numero}`">
            <div class="flex items-center gap-3">
              <img src="/images/jeu/griot/accueil.svg" alt="" class="w-14 shrink-0" aria-hidden="true">
              <p class="relative flex-1 rounded-[16px] bg-af-fond px-4 py-3 text-[17px]/[1.35] font-extrabold text-af-encre">
                {{ m.defi }}
              </p>
            </div>

            <div v-if="m.repliques.length" class="grid gap-3 sm:grid-cols-2">
              <JeuRepliqueJoute
                v-for="r in m.repliques"
                :key="r.id"
                :replique="r"
                :peuple="peuple(r.camp)"
                :votable="!m.mon_vote && r.auteur_id !== userStore.user?.id"
                :choisie="m.mon_vote === r.id"
                :signalable="r.auteur_id !== userStore.user?.id"
                :envoi="envoi"
                @voter="voterPour(m, $event)"
                @signaler="signalerReplique"
              />
            </div>
            <p v-else class="text-center text-[14px] text-af-atone">Aucune réplique encore : lancez la première !</p>

            <p v-if="m.ma_replique && m.ma_replique.etat !== 'publiee'" class="rounded-xl px-3 py-2 text-[13px]/[1.5]" :class="m.ma_replique.etat === 'rejetee' ? 'bg-af-live/[0.06] text-af-live' : 'bg-af-fond text-af-corps'">
              <font-awesome-icon :icon="m.ma_replique.etat === 'en_attente' ? 'fa-solid fa-hourglass-half' : 'fa-solid fa-circle-exclamation'" />
              <template v-if="m.ma_replique.etat === 'en_attente'"> Votre réplique est en relecture.</template>
              <template v-else-if="m.ma_replique.etat === 'rejetee'"> Réplique refusée ({{ m.ma_replique.motif_rejet }}). Proposez-en une autre.</template>
              <template v-else> Réplique suspendue après des signalements.</template>
            </p>

            <form v-if="manchePeutRecevoir(m)" class="flex flex-col gap-2 border-t border-af-bordure pt-4" @submit.prevent="envoyer(m)">
              <JeuBoutonJeu v-if="!userStore.accessToken" icone="fa-solid fa-feather" @click="versConnexion">Se connecter pour répliquer</JeuBoutonJeu>
              <template v-else-if="joute.mon_camp || campChoisi">
                <label class="sr-only" :for="`replique-${m.numero}`">Votre réplique</label>
                <textarea
                  :id="`replique-${m.numero}`"
                  v-model="texte"
                  maxlength="280"
                  rows="2"
                  required
                  class="w-full rounded-[14px] border-2 bg-af-surface px-3.5 py-2.5 text-[15px]/[1.5] text-af-encre focus:outline-none"
                  :class="(joute.mon_camp ?? campChoisi) === 'a' ? 'border-af-chocolat/40 focus:border-af-chocolat' : 'border-af-vert/40 focus:border-af-vert'"
                  :placeholder="`Votre réplique pour les ${peuple(joute.mon_camp ?? campChoisi)}…`"
                />
                <div class="flex flex-wrap items-center justify-between gap-2">
                  <label class="inline-flex cursor-pointer items-center gap-2 rounded-full border-2 border-af-bordure px-3 py-1.5 text-[13px] font-bold text-af-corps hover:border-af-chocolat/50">
                    <font-awesome-icon icon="fa-solid fa-microphone" />
                    {{ audio ? audio.name : 'Voix (30 s)' }}
                    <input type="file" accept="audio/*" class="sr-only" @change="choisirAudio">
                  </label>
                  <span class="ml-auto text-[12px] tabular-nums text-af-atone">{{ texte.length }}/280</span>
                  <JeuBoutonJeu icone="fa-solid fa-paper-plane" :desactive="envoi || !texte.trim()" @click="envoyer(m)">Répliquer</JeuBoutonJeu>
                </div>
              </template>
            </form>
          </section>

          <details v-else class="group rounded-[16px] border border-af-bordure bg-af-surface px-4 py-3">
            <summary class="flex cursor-pointer list-none items-center gap-3 text-[14px]">
              <span class="grid size-8 place-items-center rounded-full text-[13px] font-extrabold" :class="m.etat === 'a_venir' ? 'bg-af-bordure/60 text-af-atone' : 'bg-af-or/30 text-af-chocolat'">{{ m.numero }}</span>
              <span class="flex-1 font-bold text-af-encre">Manche {{ m.numero }}</span>
              <span class="text-[12.5px] text-af-atone">
                <template v-if="m.etat === 'a_venir'"><font-awesome-icon icon="fa-solid fa-lock" /> {{ date(m.ouverte_at) }}</template>
                <template v-else>{{ libelleIssue(m) }}</template>
              </span>
              <font-awesome-icon v-if="m.etat !== 'a_venir'" icon="fa-solid fa-chevron-down" class="text-af-atone transition group-open:rotate-180" />
            </summary>
            <div v-if="m.etat !== 'a_venir'" class="mt-3 flex flex-col gap-3">
              <p class="rounded-xl bg-af-fond px-3 py-2 text-[14.5px] font-bold text-af-encre">{{ m.defi }}</p>
              <div v-if="m.repliques.length" class="grid gap-2 sm:grid-cols-2">
                <JeuRepliqueJoute
                  v-for="r in m.repliques"
                  :key="r.id"
                  :replique="r"
                  :peuple="peuple(r.camp)"
                  :votable="false"
                  :choisie="m.mon_vote === r.id"
                  :signalable="r.auteur_id !== userStore.user?.id"
                  :envoi="envoi"
                  @signaler="signalerReplique"
                />
              </div>
            </div>
          </details>
        </template>
      </template>
    </div>

    <JeuAstuceGriot
      v-if="mancheOuverte && manchePeutRecevoir(mancheOuverte)"
      cle="joute"
      texte="Choisissez votre camp, répliquez, puis votez pour la meilleure."
    />

    <AfricansModale v-model="reglesOuvertes" titre="Les règles du ton" icone="fa-solid fa-feather">
      <ul class="flex flex-col gap-2.5 text-[14.5px]/[1.5] text-af-corps" role="list">
        <li v-for="(r, i) in REGLES_ALLIANCE" :key="r" class="flex gap-3">
          <span class="grid size-6 shrink-0 place-items-center rounded-full bg-af-orange text-[12px] font-extrabold text-af-encre">{{ i + 1 }}</span>
          {{ r }}
        </li>
      </ul>
    </AfricansModale>
  </NuxtLayout>
</template>
