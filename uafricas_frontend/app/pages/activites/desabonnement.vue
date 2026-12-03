<script setup lang="ts">
/**
 * Désabonnement des e-mails du jeu (feature 024), page PUBLIQUE : le lien
 * arrive dans chaque e-mail avec `?jeton=<uuid>` et doit fonctionner sans
 * connexion. Le serveur répond `{ desabonne: true }` même pour un jeton
 * inconnu (il ne révèle rien), d'où un message unique en cas de réussite.
 */
definePageMeta({ layout: false })
useHead({ title: 'Désabonnement | Activités | AfricanS', meta: [{ name: 'robots', content: 'noindex' }] })

const route = useRoute()
const { seDesabonner } = useLiguesAmis()

const jeton = computed(() => {
  const j = route.query.jeton
  return typeof j === 'string' ? j.trim() : ''
})

const etat = ref<'chargement' | 'fait' | 'sans_jeton' | 'erreur'>('chargement')

onMounted(async () => {
  if (!jeton.value) {
    etat.value = 'sans_jeton'
    return
  }
  try {
    await seDesabonner(jeton.value)
    etat.value = 'fait'
  }
  catch {
    etat.value = 'erreur'
  }
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Désabonnement' }]" />
    </template>

    <div class="mx-auto flex max-w-xl flex-col gap-4 py-10">
      <h1 class="text-[24px]/[1.3] font-bold text-af-encre">E-mails du jeu</h1>

      <div v-if="etat === 'chargement'" class="h-28 animate-pulse rounded-[10px] bg-af-bordure" />

      <div v-else-if="etat === 'fait'" class="flex gap-4 rounded-[10px] border border-af-bordure bg-af-surface px-5 py-6" role="status">
        <font-awesome-icon icon="fa-solid fa-circle-check" class="mt-0.5 text-2xl text-af-vert" />
        <div>
          <p class="text-[15px]/[1.6] text-af-encre">
            Vous ne recevrez plus les e-mails du jeu. Les notifications restent visibles dans la cloche du site.
          </p>
          <NuxtLink to="/activites" class="mt-3 inline-block font-semibold text-af-chocolat hover:underline">Retour aux activités</NuxtLink>
        </div>
      </div>

      <div v-else class="flex gap-4 rounded-[10px] border border-af-live/40 bg-af-surface px-5 py-6" role="alert">
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" class="mt-0.5 text-2xl text-af-live" />
        <div>
          <p class="text-[15px]/[1.6] text-af-encre">
            <template v-if="etat === 'sans_jeton'">
              Ce lien de désabonnement est incomplet : il lui manque son jeton. Utilisez le lien reçu dans l'e-mail,
              ou désactivez les e-mails du jeu depuis la page de votre ligue.
            </template>
            <template v-else>
              Ce lien de désabonnement n'est pas valide ou le service est momentanément indisponible. Réessayez plus tard,
              ou désactivez les e-mails du jeu depuis la page de votre ligue.
            </template>
          </p>
          <NuxtLink to="/activites/ligue" class="mt-3 inline-block font-semibold text-af-chocolat hover:underline">Ma ligue</NuxtLink>
        </div>
      </div>
    </div>
  </NuxtLayout>
</template>
