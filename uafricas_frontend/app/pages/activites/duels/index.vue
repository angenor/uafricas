<script setup lang="ts">
/**
 * Mes duels (feature 013). Chaque duel est résolu par le serveur avant d'être
 * listé : un forfait ou une expiration apparaît sans que personne l'ait
 * déclenché. Les signaux SSE `duel_*` font relire la liste.
 */
import { messageErreurJeu } from '~/composables/useJeu'
import type { DuelAPI, MesDuelsAPI } from '~/composables/useDuels'

definePageMeta({ layout: false, middleware: 'auth' })

const { t } = useI18n()
useHead({ title: () => t('jeu.titre_page', { titre: t('jeu.bilan.mes_duels') }) })

const { listerDuels, accepter, refuser, jouer, signal } = useDuels()
const userStore = useUserStore()

const duels = ref<MesDuelsAPI | null>(null)
const chargement = ref(true)
const occupe = ref(false)
const erreur = ref('')
const proposition = ref(false)
const message = ref('')
const victoires = computed(() => duels.value?.termines.filter(d => d.vainqueur_id === userStore.user?.id).length ?? 0)

const charger = async () => {
  try {
    duels.value = await listerDuels()
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, t('jeu.mes_duels.echec'))
  }
  finally {
    chargement.value = false
  }
}

const agir = async (action: () => Promise<unknown>) => {
  erreur.value = ''
  occupe.value = true
  try {
    await action()
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, t('commun.etats.erreur_generique'))
  }
  finally {
    occupe.value = false
  }
}

const lancer = async (duel: DuelAPI) => {
  occupe.value = true
  try {
    const res = await jouer(duel.id)
    if (res) await navigateTo(`/activites/partie/${res.partie_id}`)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, t('commun.etats.erreur_generique'))
    await charger()
  }
  finally {
    occupe.value = false
  }
}

const apresProposition = (duel: DuelAPI & { sera_compte: boolean }) => {
  message.value = duel.sera_compte
    ? t('jeu.mes_duels.envoye')
    : t('jeu.mes_duels.envoye_amical')
  charger()
}

watch(signal, charger)
onMounted(charger)
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: t('jeu.activites'), vers: '/activites' }, { libelle: t('jeu.bilan.mes_duels') }]" />
    </template>

    <template #rail>
      <JeuRailAffrontements actuel="/activites/duels" :astuces="['Choisissez un ami et un thème : vous jouez la même série d\'épreuves.', 'Chacun joue quand il veut, dans les 48 h.', 'Le plus de bonnes réponses gagne ; à égalité, le plus rapide.']" />
    </template>

    <div class="flex flex-col gap-8 pb-24">
      <JeuEnTeteJeu
        :titre="t('jeu.bilan.mes_duels')"
        accroche="Défiez un ami sur la même série d'épreuves : chacun joue quand il veut, le meilleur l'emporte."
        :images="['/medias-jeu/culture/djembe.jpg', '/medias-jeu/culture/talking-drum.jpg']"
        :regles="['Même série', 'Chacun son tour', '48 h pour jouer']"
        :stats="duels ? [
          { valeur: victoires, libelle: victoires > 1 ? 'victoires' : 'victoire' },
          { valeur: duels.a_repondre.length + duels.a_jouer.length, libelle: 'à vous de jouer' },
          { valeur: `${duels.quotas.comptes_aujourdhui}/${duels.quotas.plafond}`, libelle: 'comptés aujourd\'hui' },
        ] : []"
      >
        <template #action>
          <JeuBoutonJeu variante="vert" icone="fa-solid fa-hand-fist" @click="proposition = true">Défier un ami</JeuBoutonJeu>
          <span v-if="duels && duels.quotas.comptes_aujourdhui >= duels.quotas.plafond" class="text-[12.5px] text-white/75">Plafond du jour atteint : les prochains duels seront amicaux.</span>
        </template>
      </JeuEnTeteJeu>

      <p v-if="message" class="rounded-lg border border-af-vert/40 bg-af-vert/5 px-4 py-3 text-[14px]/[1.5] text-af-encre">
        {{ message }}
      </p>
      <p v-if="erreur" class="rounded-lg border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live" role="alert">
        {{ erreur }}
      </p>

      <div v-if="chargement" class="h-64 animate-pulse rounded-lg bg-af-bordure" />
      <JeuEtatVide
        v-else-if="duels && !duels.a_repondre.length && !duels.a_jouer.length && !duels.en_attente.length && !duels.termines.length"
        humeur="accueil"
        titre="Aucun duel pour l'instant."
        texte="Lancez le premier : choisissez un ami et un thème, il a 48 h pour relever le défi."
      >
        <JeuBoutonJeu variante="vert" icone="fa-solid fa-hand-fist" @click="proposition = true">Défier un ami</JeuBoutonJeu>
      </JeuEtatVide>
      <JeuListeDuels
        v-else-if="duels"
        :duels="duels"
        :moi-id="userStore.user?.id ?? null"
        :occupe="occupe"
        @accepter="d => agir(() => accepter(d.id))"
        @refuser="d => agir(() => refuser(d.id))"
        @jouer="lancer"
      />
    </div>

    <JeuProposerDuelModal v-model="proposition" @propose="apresProposition" />
  </NuxtLayout>
</template>
