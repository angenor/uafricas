<script setup lang="ts">
/**
 * Afrofactcheck (maquette de l'équipe, `Bouillons/afrofactcheck-v1`) : une
 * seule page, l'écran est dans l'adresse (`?vue=pays|liste|jeu|duel`). Les
 * anciennes publications Factcheck restent lisibles sous « Lancés par les
 * membres », et leur lien `?pub=` ouvre leur fiche.
 */
import type { DepartSujet, Sujet, Verite } from '~/composables/useAfrofactcheck'

definePageMeta({ layout: false })

const { t } = useI18n()
const api = useAfrofactcheck()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { route, vue, image } = useEcranFactcheck()

const cible = computed(() => {
  const id = route.query.sujet ?? route.query.pub
  return typeof id === 'string' && vue.value !== 'jeu' ? id : null
})
// L'aperçu des réseaux sociaux montre la phrase, jamais sa réponse.
const { data: partage } = await useAsyncData('factcheck-partage', async () => cible.value ? await api.sujet(cible.value).catch(() => null) : null)
useApercuSocial(() => ({
  titre: partage.value ? `« ${partage.value.phrase} »` : t('factcheck.meta.titre'),
  description: t('factcheck.meta.description'),
  image: partage.value ? image(partage.value).src : '/afrofactcheck/photos/gizeh.webp',
}))

const fiche = shallowRef<{ sujet: Sujet, verite?: Verite | null } | null>(null)
const formulaire = shallowRef<{ depart?: DepartSujet, corrige?: Sujet | null } | null>(null)

const exigerCompte = () => {
  if (userStore.isAuthenticated) return true
  redirigerVersConnexion()
  return false
}
provide(CLE_FACTCHECK, {
  ouvrirFiche: (sujet, verite) => { fiche.value = { sujet, verite } },
  lancer: (depart) => { formulaire.value = { depart } },
  exigerCompte,
})
useOuvrirDepuisAdresse(() => { formulaire.value = {} })

onMounted(async () => {
  if (partage.value) fiche.value = { sujet: partage.value }
  // Une partie jouée avant de se connecter rejoint le compte.
  const attente = sessionStorage.getItem('factcheck-a-garder')
  if (attente && userStore.isAuthenticated) {
    sessionStorage.removeItem('factcheck-a-garder')
    await api.garder(attente).catch(() => {})
  }
})
watch(cible, async (id) => { if (id) { const s = await api.sujet(id).catch(() => null); if (s) fiche.value = { sujet: s } } })
async function voir(id: string) {
  formulaire.value = null
  const sujet = await api.sujet(id).catch(() => null)
  if (sujet) fiche.value = { sujet }
}
const corriger = () => { formulaire.value = { corrige: fiche.value!.sujet }; fiche.value = null }
</script>

<template>
  <NuxtLayout name="africans-large">
    <FactcheckBarre @lancer="formulaire = {}" />
    <Suspense>
      <div :key="vue" class="flex-1">
        <FactcheckCarte v-if="vue === 'pays'" />
        <FactcheckListe v-else-if="vue === 'liste'" />
        <FactcheckJeu v-else-if="vue === 'jeu'" />
        <FactcheckDuel v-else-if="vue === 'duel'" />
        <FactcheckAccueil v-else />
      </div>
    </Suspense>
    <FactcheckLancer v-if="formulaire" v-bind="formulaire" @close="formulaire = null" @voir="voir" />
    <FactcheckFiche v-if="fiche" :key="fiche.sujet.id" v-bind="fiche" @close="fiche = null" @corriger="corriger" />
  </NuxtLayout>
</template>
