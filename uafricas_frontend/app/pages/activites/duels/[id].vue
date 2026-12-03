<script setup lang="ts">
/**
 * Un duel (feature 013), vu de l'un des deux joueurs.
 *
 * Le résultat de l'autre n'est affiché qu'une fois le duel terminé : on ne joue
 * pas en connaissant le score à battre. Un duel amical (plafond du jour
 * atteint) le dit avant qu'on joue.
 */
import { dureeRestante, messageErreurJeu } from '~/composables/useJeu'
import { resultatDuel, type DuelAPI } from '~/composables/useDuels'

definePageMeta({ layout: false, middleware: 'auth' })

const route = useRoute()
const id = computed(() => String(route.params.id))

const { obtenirDuel, accepter, refuser, annuler, jouer, convertir, signal, dernierSignal } = useDuels()
const userStore = useUserStore()
const moiId = computed(() => userStore.user?.id ?? null)

const duel = ref<DuelAPI | null>(null)
const chargement = ref(true)
const occupe = ref(false)
const erreur = ref('')

const nomAdversaire = computed(() =>
  duel.value?.adversaire ? `${duel.value.adversaire.prenom} ${duel.value.adversaire.nom}` : 'Votre adversaire',
)

useHead(() => ({ title: `Duel contre ${nomAdversaire.value} | AfricanS` }))

const jAiFini = computed(() => duel.value?.ma_partie != null && duel.value.ma_partie.etat !== 'en_cours')
const peutJouer = computed(() =>
  duel.value != null && duel.value.mode === 'differe'
  && ['accepte', 'en_cours'].includes(duel.value.etat) && !jAiFini.value,
)
/** Duel direct accepté ou en cours : on est dans la salle. */
const enSalle = computed(() =>
  duel.value?.mode === 'direct' && ['accepte', 'en_cours'].includes(duel.value.etat),
)
/** Un duel direct resté sans réponse peut être rouvert en différé par son auteur. */
const convertible = computed(() =>
  duel.value?.mode === 'direct' && duel.value.etat === 'expire' && duel.value.je_propose,
)

const rouvrirEnDiffere = async () => {
  occupe.value = true
  erreur.value = ''
  try {
    const nouveau = await convertir(id.value)
    if (nouveau) await navigateTo(`/activites/duels/${nouveau.id}`)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e)
  }
  finally {
    occupe.value = false
  }
}

const statut = computed(() => {
  const d = duel.value
  if (!d) return ''
  switch (d.etat) {
    case 'propose':
      if (d.mode === 'direct') {
        return d.je_propose
          ? `Duel en direct : en attente de ${nomAdversaire.value}. Il a quelques minutes pour accepter.`
          : `${nomAdversaire.value} vous défie en direct.`
      }
      return d.je_propose ? `En attente de la réponse de ${nomAdversaire.value}.` : `${nomAdversaire.value} vous défie.`
    case 'accepte':
    case 'en_cours':
      if (d.mode === 'direct') return ''
      return jAiFini.value
        ? `Vous avez joué. Le résultat tombera quand ${nomAdversaire.value} aura joué, ou à l'échéance.`
        : 'À vous de jouer.'
    default:
      return resultatDuel(d, moiId.value)
  }
})

const duree = (ms: number) => {
  const s = Math.round(ms / 1000)
  return s >= 60 ? `${Math.floor(s / 60)} min ${String(s % 60).padStart(2, '0')}` : `${s} s`
}

const charger = async () => {
  try {
    duel.value = await obtenirDuel(id.value)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'Ce duel est introuvable.')
  }
  finally {
    chargement.value = false
  }
}

const agir = async (action: () => Promise<DuelAPI | null>) => {
  erreur.value = ''
  occupe.value = true
  try {
    duel.value = (await action()) ?? duel.value
  }
  catch (e) {
    erreur.value = messageErreurJeu(e)
    await charger()
  }
  finally {
    occupe.value = false
  }
}

const lancer = async () => {
  occupe.value = true
  try {
    const res = await jouer(id.value)
    if (res) await navigateTo(`/activites/partie/${res.partie_id}`)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e)
    await charger()
  }
  finally {
    occupe.value = false
  }
}

// Un signal sur CE duel : on relit.
watch(signal, () => {
  if (dernierSignal.value?.duel_id === id.value) charger()
})
onMounted(charger)

// ── Arène ─────────────────────────────────────────────────────────────────
const termine = computed(() => duel.value?.etat === 'termine')
const ouvert = computed(() => !!duel.value && !['termine', 'refuse', 'annule', 'expire'].includes(duel.value.etat))
const monNom = computed(() => userStore.user ? `${userStore.user.prenom} ${userStore.user.nom}` : 'Vous')
const cotes = computed(() => {
  const d = duel.value
  if (!d) return []
  return [
    { cle: 'moi', libelle: 'Vous', nom: monNom.value, photo: urlMedia(userStore.user?.photo_url), partie: d.ma_partie, gagne: !!d.vainqueur_id && d.vainqueur_id === moiId.value },
    { cle: 'lui', libelle: d.adversaire?.prenom ?? 'Adversaire', nom: nomAdversaire.value, photo: urlMedia(d.adversaire?.photoUrl), partie: d.sa_partie, gagne: !!d.vainqueur_id && d.vainqueur_id !== moiId.value },
  ]
})
const statsEnTete = computed(() => {
  const d = duel.value
  if (!d) return []
  return [
    ...(d.nombre_epreuves ? [{ valeur: d.nombre_epreuves, libelle: 'questions' }] : []),
    ...(ouvert.value ? [{ valeur: dureeRestante(d.echeance_at), libelle: 'pour jouer' }] : []),
    ...(termine.value && d.mon_gain > 0 ? [{ valeur: `+${d.mon_gain}`, libelle: 'score gagné' }] : []),
  ]
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Activités', vers: '/activites' },
          { libelle: 'Mes duels', vers: '/activites/duels' },
          { libelle: 'Duel' },
        ]"
      />
    </template>

    <template #rail>
      <JeuRailAffrontements
        actuel="/activites/duels"
        :astuces="[
          'Le score de l\'autre reste caché tant que le duel n\'est pas fini.',
          'Même série pour les deux : à égalité de bonnes réponses, le plus rapide gagne.',
          'Au-delà du nombre de duels comptés du jour, un duel reste amical.',
        ]"
      />
    </template>

    <div class="flex flex-col gap-6 pb-24">
      <div v-if="chargement" class="h-72 animate-pulse rounded-[22px] bg-af-bordure" />

      <JeuEtatVide v-else-if="!duel" titre="Ce duel a quitté l'arène." :texte="erreur || 'Il est introuvable.'">
        <JeuBoutonJeu icone="fa-solid fa-hand-fist" vers="/activites/duels">Mes duels</JeuBoutonJeu>
      </JeuEtatVide>

      <template v-else>
        <JeuEnTeteJeu
          :sur-titre="`${duel.mode === 'direct' ? 'Duel en direct' : 'Duel'} · ${duel.module_libelle}`"
          :titre="`Vous contre ${duel.adversaire?.prenom ?? 'votre adversaire'}`"
          :accroche="statut || undefined"
          :images="['/medias-jeu/culture/talking-drum.jpg']"
          :stats="statsEnTete"
        >
          <template #action>
            <template v-if="duel.etat === 'propose' && !duel.je_propose">
              <JeuBoutonJeu icone="fa-solid fa-check" :desactive="occupe" @click="agir(() => accepter(duel!.id))">Accepter</JeuBoutonJeu>
              <JeuBoutonJeu variante="blanc" :desactive="occupe" @click="agir(() => refuser(duel!.id))">Refuser</JeuBoutonJeu>
            </template>
            <JeuBoutonJeu
              v-else-if="duel.etat === 'propose' && duel.je_propose"
              variante="blanc"
              :desactive="occupe"
              @click="agir(() => annuler(duel!.id))"
            >
              Annuler le défi
            </JeuBoutonJeu>
            <JeuBoutonJeu v-if="convertible" icone="fa-solid fa-rotate-right" :desactive="occupe" @click="rouvrirEnDiffere">
              Transformer en duel différé
            </JeuBoutonJeu>
            <JeuBoutonJeu v-if="peutJouer" icone="fa-solid fa-play" :desactive="occupe" @click="lancer">
              {{ duel.ma_partie ? 'Reprendre ma partie' : 'Jouer ma partie' }}
            </JeuBoutonJeu>
            <JeuBoutonJeu v-if="termine" variante="blanc" icone="fa-solid fa-hand-fist" vers="/activites/duels">Nouveau duel</JeuBoutonJeu>
            <p v-if="erreur" class="w-full text-[14px]/[1.4] font-semibold text-af-or" role="alert">{{ erreur }}</p>
          </template>

          <!-- Le face-à-face : les deux joueurs, leurs scores une fois le duel fini. -->
          <template #scene>
            <div class="relative grid w-full grid-cols-2 gap-3">
              <div
                v-for="c in cotes"
                :key="c.cle"
                class="flex flex-col items-center gap-2 rounded-[18px] px-3 py-5 text-center"
                :class="c.gagne ? 'bg-af-or/20 ring-2 ring-af-or' : 'bg-white/10'"
              >
                <span class="relative rounded-full bg-af-surface ring-4 ring-white/80">
                  <AfricansAvatar :nom="c.nom" :src="c.photo ?? undefined" :taille="72" />
                  <span v-if="c.gagne" class="absolute -top-3 left-1/2 -translate-x-1/2 text-[22px] text-af-or drop-shadow" aria-label="Vainqueur">
                    <font-awesome-icon icon="fa-solid fa-crown" />
                  </span>
                </span>
                <span class="w-full truncate text-[15px] font-extrabold">{{ c.libelle }}</span>
                <template v-if="termine">
                  <span v-if="c.partie" class="text-[34px]/[1] font-extrabold tabular-nums">{{ c.partie.bonnes }}<span class="text-[16px] text-white/60">/{{ duel.nombre_epreuves }}</span></span>
                  <span v-if="c.partie" class="text-[12.5px] font-semibold text-white/75"><font-awesome-icon icon="fa-solid fa-stopwatch" class="mr-1" />{{ duree(c.partie.temps_total_ms) }}</span>
                  <span v-else class="text-[13px] text-white/70">n'a pas joué à temps</span>
                </template>
                <span v-else class="rounded-full bg-white/15 px-2.5 py-1 text-[12px] font-bold">
                  <template v-if="c.cle === 'moi'">{{ jAiFini ? 'a joué' : peutJouer ? 'à vous !' : 'prêt' }}</template>
                  <template v-else>{{ duel.etat === 'propose' ? (duel.je_propose ? 'doit accepter' : 'vous défie') : '?' }}</template>
                </span>
              </div>
              <span class="absolute top-1/2 left-1/2 grid size-13 -translate-1/2 place-items-center rounded-full border-4 border-[#14131C] bg-af-orange text-[16px] font-extrabold text-af-encre" aria-hidden="true">VS</span>
            </div>
          </template>
        </JeuEnTeteJeu>

        <p
          v-if="!duel.compte"
          class="flex items-center gap-2.5 rounded-[14px] border border-af-bordure bg-af-surface px-4 py-3 text-[14px]/[1.5] text-af-corps"
        >
          <span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-orange/15 text-af-chocolat"><font-awesome-icon icon="fa-solid fa-handshake" /></span>
          Duel amical : le plafond de duels comptés du jour est atteint, celui-ci ne rapporte rien.
        </p>

        <!-- Duel direct : la salle, au même moment pour les deux -->
        <JeuDuelDirectSalle
          v-if="enSalle"
          :duel-id="duel.id"
          :adversaire-nom="duel.adversaire?.prenom ?? nomAdversaire"
          @termine="charger"
        />
      </template>
    </div>
  </NuxtLayout>
</template>
