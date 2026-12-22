/**
 * Ouvre un formulaire quand l'adresse le demande (`?proposer=1`), comme les
 * boutons « Plus » du fil y mènent (étape 3). Le paramètre est retiré de
 * l'adresse : revenir en arrière ne rouvre pas le formulaire. La session est
 * restaurée avant, sans quoi un membre connecté serait renvoyé à la connexion.
 */
export function useOuvrirDepuisAdresse(ouvrir: () => void, cle = 'proposer') {
  const route = useRoute()
  const { initAuth } = useAuth()
  onMounted(async () => {
    if (route.query[cle] !== '1') return
    await navigateTo({ query: { ...route.query, [cle]: undefined } }, { replace: true })
    await initAuth()
    ouvrir()
  })
}
