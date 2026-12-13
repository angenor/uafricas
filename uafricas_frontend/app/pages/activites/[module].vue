<script setup lang="ts">
import type { TitresModuleAPI } from '~/composables/useLigue'
/**
 * Espace d'activités d'un module (feature 013).
 *
 * La page se consulte sans connexion ; jouer mène à la connexion (FR-001).
 *
 * L'entraînement est ANNONCÉ avant de commencer (FR-016) : le serveur refuse
 * une partie libre quand le membre a joué toutes les épreuves, et c'est ce
 * refus qui ouvre la modale. On ne peut pas tomber dans un entraînement sans
 * l'avoir accepté.
 */
import { estRefusEntrainement, messageErreurJeu, type ModuleJeuAPI } from '~/composables/useJeu'

definePageMeta({ layout: false })

const { t } = useI18n()
const route = useRoute()
const code = computed(() => String(route.params.module))

const { listerModules, creerPartie } = useJeu()
const { titresModule } = useLigue()
/** Champion et Légende locale du module, sur 90 jours (feature 017, US3). */
const titres = ref<TitresModuleAPI | null>(null)
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()

const moduleJeu = ref<ModuleJeuAPI | null>(null)
/** Les autres quiz, en médailles sous l'en-tête : on enchaîne sans repasser par le hub. */
const autresModules = ref<ModuleJeuAPI[]>([])
/** Deux photos libres par module (`public/medias-jeu`), pour l'en-tête. */
const IMAGES_MODULES: Record<string, string[]> = {
  afrolang: ['/medias-jeu/culture/kora.jpg', '/medias-jeu/culture/talking-drum.jpg'],
  codimoi: ['/medias-jeu/culture/bogolan.jpg', '/medias-jeu/culture/kente.jpg'],
  afripulse: ['/medias-jeu/sites/ma-ait-ben-haddou.jpg', '/medias-jeu/sites/tz-kilimandjaro.jpg'],
  factcheck: ['/medias-jeu/culture/masque-senoufo.jpg', '/medias-jeu/sites/ml-tombouctou-djingareyber.jpg'],
  // Aucune photo d'une épreuve « Quatre regards » : l'en-tête ne doit rien souffler.
  regards: ['/medias-jeu/sites/mg-allee-baobabs.jpg', '/medias-jeu/culture/kente.jpg'],
}
const TONS_MODULES: Record<string, 'chocolat' | 'vert' | 'orange' | 'encre'> = { afrolang: 'vert', codimoi: 'chocolat', afripulse: 'orange', factcheck: 'encre', regards: 'chocolat' }
const ACCROCHES: Record<string, string> = {
  afrolang: 'Mots, salutations et écritures : les langues d\'Afrique en dix épreuves.',
  codimoi: 'Retrouvez les proverbes et les citations du continent.',
  afripulse: 'Pays, capitales, sites, cultures et économies d\'Afrique.',
  factcheck: 'Vrai ou faux ? Démêlez les idées reçues sur l\'Afrique.',
  regards: 'Quatre photos montrent un même mot : trouvez-le avec les lettres proposées.',
}
const chargement = ref(true)
const lancement = ref(false)
const erreur = ref('')
const entrainementPropose = ref(false)
const proposition = ref(false)
const messageDuel = ref('')

const defier = () => {
  if (!userStore.isAuthenticated) {
    redirigerVersConnexion()
    return
  }
  proposition.value = true
}

useHead(() => ({ title: t('jeu.titre_page', { titre: moduleJeu.value?.libelle ?? t('jeu.activites') }) }))

onMounted(async () => {
  try {
    const tous = await listerModules()
    moduleJeu.value = tous.find(m => m.code === code.value) ?? null
    autresModules.value = tous.filter(m => m.code !== code.value)
    titresModule(code.value).then((t) => { titres.value = t }).catch(() => { titres.value = null })
  }
  catch {
    erreur.value = t('jeu.module_page.echec_chargement')
  }
  finally {
    chargement.value = false
  }
})

const lancer = async (entrainement = false) => {
  if (!userStore.isAuthenticated) {
    redirigerVersConnexion()
    return
  }
  erreur.value = ''
  lancement.value = true
  try {
    const partie = await creerPartie(code.value, { entrainement })
    if (partie) await navigateTo(`/activites/partie/${partie.id}`)
  }
  catch (e) {
    if (!entrainement && estRefusEntrainement(e)) {
      entrainementPropose.value = true
    }
    else {
      erreur.value = messageErreurJeu(e, t('jeu.module_page.echec_lancement'))
    }
  }
  finally {
    lancement.value = false
  }
}

const accepterEntrainement = async () => {
  entrainementPropose.value = false
  await lancer(true)
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: t('jeu.activites'), vers: '/activites' }, { libelle: moduleJeu?.libelle ?? '…' }]"
      />
    </template>

    <!-- Rail : les titres du module et la règle du jeu. -->
    <template #rail>
      <section v-if="titres?.champion || titres?.legende" class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-titres">
        <h2 id="titre-titres" class="flex items-center gap-2 text-[15px]/[1.4] font-bold text-af-encre">
          <font-awesome-icon icon="fa-solid fa-crown" class="text-af-or" />
          Les titres du module
        </h2>
        <div v-if="titres?.champion" class="flex items-center gap-3">
          <span class="grid size-10 shrink-0 place-items-center rounded-full bg-af-or/25 text-af-chocolat"><font-awesome-icon icon="fa-solid fa-crown" /></span>
          <div class="min-w-0">
            <p class="text-[11px] font-bold tracking-wide text-af-chocolat uppercase">Champion</p>
            <p class="truncate text-[14px] font-bold text-af-encre">{{ titres.champion.nom }}</p>
            <p class="text-[12px] text-af-atone">{{ titres.champion.score }} points sur 90 jours</p>
          </div>
        </div>
        <div v-if="titres?.legende" class="flex items-center gap-3">
          <span class="grid size-10 shrink-0 place-items-center rounded-full bg-af-vert/10 text-af-vert"><font-awesome-icon icon="fa-solid fa-fire" /></span>
          <div class="min-w-0">
            <p class="text-[11px] font-bold tracking-wide text-af-vert uppercase">Légende locale</p>
            <p class="truncate text-[14px] font-bold text-af-encre">{{ titres.legende.nom }}</p>
            <p class="text-[12px] text-af-atone">{{ titres.legende.jours }} jours joués sur 90</p>
          </div>
        </div>
      </section>
      <section class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-regles">
        <h2 id="titre-regles" class="text-[15px]/[1.4] font-bold text-af-encre">{{ t('jeu.module_page.comment') }}</h2>
        <ul class="flex flex-col gap-3 text-[13px]/[1.45] text-af-corps" role="list">
          <li class="flex gap-3"><font-awesome-icon icon="fa-solid fa-stopwatch" class="mt-0.5 text-af-chocolat" />{{ t('jeu.module_page.regle_temps') }}</li>
          <li class="flex gap-3"><font-awesome-icon icon="fa-solid fa-lightbulb" class="mt-0.5 text-af-chocolat" />{{ t('jeu.module_page.regle_correction') }}</li>
          <li class="flex gap-3"><font-awesome-icon icon="fa-solid fa-star" class="mt-0.5 text-af-chocolat" />{{ t('jeu.module_page.regle_score') }}</li>
        </ul>
      </section>
    </template>

    <div class="flex flex-col gap-10 pb-16">
      <div v-if="chargement" class="h-64 animate-pulse rounded-lg bg-af-bordure" />

      <JeuEtatVide
        v-else-if="!moduleJeu"
        :titre="t('jeu.module_page.ferme_titre')"
        :texte="erreur || t('jeu.module_page.ferme_texte')"
      >
        <JeuBoutonJeu variante="contour" icone="fa-solid fa-gamepad" vers="/activites">{{ t('jeu.module_page.voir_activites') }}</JeuBoutonJeu>
      </JeuEtatVide>

      <template v-else>
        <JeuEnTeteJeu
          sur-titre="Quiz par thème"
          :titre="moduleJeu.libelle"
          :accroche="ACCROCHES[moduleJeu.code] ?? 'Une série d\'épreuves sur ce thème.'"
          :images="IMAGES_MODULES[moduleJeu.code] ?? IMAGES_MODULES.afripulse"
          :regles="['10 épreuves', 'Temps limité', 'Score à la 1re réponse']"
          :stats="moduleJeu.disponible ? [{ valeur: moduleJeu.epreuves_jouables, libelle: 'épreuves à jouer' }] : []"
        >
          <template #action>
            <JeuBoutonJeu icone="fa-solid fa-play" :desactive="!moduleJeu.disponible || lancement" @click="lancer()">
              {{ lancement ? t('jeu.module_page.preparation') : moduleJeu.disponible ? t('jeu.module_page.jouer_partie') : 'Bientôt disponible' }}
            </JeuBoutonJeu>
            <JeuBoutonJeu variante="blanc" icone="fa-solid fa-hand-fist" :desactive="!moduleJeu.disponible" @click="defier">
              {{ t('jeu.proposer_duel.titre') }}
            </JeuBoutonJeu>
          </template>
          <template #scene>
            <span class="mx-auto grid size-40 place-items-center rounded-full bg-white/10 ring-2 ring-white/10 sm:size-48" aria-hidden="true">
              <span class="grid size-28 place-items-center rounded-full text-[52px] sm:size-36 sm:text-[64px]" :class="{ vert: 'bg-af-vert text-white', chocolat: 'bg-af-chocolat text-white', orange: 'bg-af-orange text-af-encre', encre: 'bg-af-indigo text-white' }[TONS_MODULES[moduleJeu.code] ?? 'chocolat']">
                <font-awesome-icon :icon="`fa-solid fa-${moduleJeu.icone || 'gamepad'}`" />
              </span>
            </span>
          </template>
        </JeuEnTeteJeu>

        <p
          v-if="erreur"
          class="flex items-center gap-2 rounded-lg border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
          role="alert"
        >
          <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
          {{ erreur }}
        </p>

        <p class="-mt-4 text-[14px] text-af-corps">
          Vous voulez lire avant de jouer ?
          <NuxtLink :to="moduleJeu.route" class="font-bold text-af-chocolat underline-offset-2 hover:underline">Ouvrir {{ moduleJeu.libelle }}</NuxtLink>
        </p>

        <section v-if="autresModules.length" class="flex flex-col gap-4" aria-labelledby="titre-autres-quiz">
          <h2 id="titre-autres-quiz" class="text-[20px]/[1.3] font-bold text-af-encre">Les autres quiz</h2>
          <div class="grid grid-cols-2 gap-4 lg:grid-cols-3">
            <JeuTuileActivite
              v-for="m in autresModules"
              :key="m.code"
              :vers="m.disponible ? `/activites/${m.code}` : m.route"
              :icone="`fa-solid fa-${m.icone || 'gamepad'}`"
              :titre="m.libelle"
              :texte="ACCROCHES[m.code] ?? 'Une série d\'épreuves sur ce thème.'"
              :meta="m.disponible ? `${m.epreuves_jouables} épreuves` : 'En préparation'"
              :attenue="!m.disponible"
              forme="medaille"
              :ton="m.disponible ? TONS_MODULES[m.code] ?? 'chocolat' : 'atone'"
            />
          </div>
        </section>
      </template>
    </div>

    <p v-if="messageDuel" class="sr-only" role="status">{{ messageDuel }}</p>
    <JeuProposerDuelModal
      v-model="proposition"
      :module-initial="code"
      @propose="d => { messageDuel = t('jeu.mes_duels.envoye'); navigateTo(`/activites/duels/${d.id}`) }"
    />

    <AfricansModale
      v-model="entrainementPropose"
      :titre="t('jeu.module_page.tout_joue')"
      icone="fa-solid fa-trophy"
    >
      <i18n-t scope="global" keypath="jeu.module_page.entrainement_texte" tag="p" class="text-[15px]/[1.6] text-af-corps">
        <template #entrainement><strong>{{ t('jeu.module_page.entrainement') }}</strong></template>
        <template #aucun_score><strong>{{ t('jeu.module_page.aucun_score') }}</strong></template>
      </i18n-t>
      <template #actions>
        <button
          type="button"
          class="text-base font-bold text-af-chocolat transition hover:opacity-70"
          @click="entrainementPropose = false"
        >
          {{ t('jeu.module_page.plus_tard') }}
        </button>
        <AfricansBouton icone="fa-solid fa-play" @click="accepterEntrainement">
          {{ t('jeu.module_page.s_entrainer') }}
        </AfricansBouton>
      </template>
    </AfricansModale>
  </NuxtLayout>
</template>
