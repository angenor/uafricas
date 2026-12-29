<script setup lang="ts">
/** L'auteur dit à quel projet son travail peut servir ; pour une étude commandée, ce qu'on en reprend et ses chiffres. */
const props = defineProps<{ livre: string }>()
const emit = defineEmits<{ fait: [] }>()
const { t } = useI18n()
const { lireApport, ecrireApport } = useProjetsLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const id = useId()
const pret = ref(false)
const commande = ref(false)
const noms = ref<Record<string, string[]>>({})
const erreur = ref('')
const enCours = ref(false)
const d = reactive({ projet: '', a_reprendre: '', a_refaire: '', chiffres: [] as { nom: string, valeur: string }[] })
const ligneVide = () => ({ nom: '', valeur: '' })
onMounted(async () => {
  try {
    const a = await lireApport(props.livre)
    Object.assign(d, { projet: a.projet ?? '', a_reprendre: a.a_reprendre.join('\n'), a_refaire: a.a_refaire.join('\n'), chiffres: a.chiffres.length ? a.chiffres : [ligneVide(), ligneVide()] })
    commande.value = a.commande
    noms.value = a.noms
    pret.value = true
  }
  catch (e) { erreur.value = messageErreur(e) }
})
const lignes = (x: string) => x.split('\n').map(l => l.trim()).filter(Boolean)
async function garder() {
  erreur.value = ''
  enCours.value = true
  try { await ecrireApport(props.livre, { projet: d.projet || null, a_reprendre: lignes(d.a_reprendre), a_refaire: lignes(d.a_refaire), chiffres: d.chiffres }); emit('fait') }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
</script>

<template>
  <form novalidate @submit.prevent="garder">
    <template v-if="pret">
      <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.projets.auteur.lequel') }}<select v-model="d.projet" :class="CHAMP_LIBRAFRICA"><option value="">{{ t('librafrica.projets.auteur.aucun') }}</option><option v-for="k in PROJETS_LIBRAFRICA" :key="k" :value="k">{{ t(`librafrica.projets.nom.${k}`) }}</option></select></label>
      <template v-if="commande && d.projet">
        <label v-for="k in (['a_reprendre', 'a_refaire'] as const)" :key="k" class="mt-5" :class="INTITULE_LIBRAFRICA">{{ t(`librafrica.projets.auteur.${k}`) }}<textarea v-model="d[k]" rows="3" :class="CHAMP_LIBRAFRICA" :placeholder="t(`librafrica.projets.auteur.${k}_place`)" /></label>
        <p class="mt-1.5 text-af-atone">{{ t('librafrica.projets.auteur.lignes') }}</p>
        <fieldset class="mt-5"><legend :class="INTITULE_LIBRAFRICA">{{ t('librafrica.projets.auteur.chiffres') }}</legend>
          <p class="mt-1 text-af-atone">{{ t('librafrica.projets.auteur.chiffres_texte') }}</p>
          <div v-for="(c, i) in d.chiffres" :key="i" class="grid grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)] gap-2.5"><input v-model="c.nom" maxlength="60" :list="`${id}-noms`" :class="CHAMP_LIBRAFRICA" :aria-label="t('librafrica.projets.auteur.nom')" :placeholder="t('librafrica.projets.auteur.nom_place')"><input v-model="c.valeur" maxlength="60" :class="CHAMP_LIBRAFRICA" :aria-label="t('librafrica.projets.auteur.valeur')" :placeholder="t('librafrica.projets.auteur.valeur_place')"></div>
          <datalist :id="`${id}-noms`"><option v-for="n in noms[d.projet] ?? []" :key="n" :value="n" /></datalist>
          <button v-if="d.chiffres.length < 12" type="button" class="mt-2 min-h-11 font-semibold text-af-chocolat underline underline-offset-3" @click="d.chiffres.push(ligneVide())">{{ t('librafrica.projets.auteur.ajouter') }}</button>
        </fieldset>
      </template>
    </template>
    <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>
    <button v-if="pret" class="mt-5" :class="BOUTON_PLEIN_LIBRAFRICA" :disabled="enCours">{{ t('commun.actions.enregistrer') }}</button>
  </form>
</template>
