<script setup lang="ts">
/**
 * Le guichet d'AfroZmarket en une phrase : « Je veux vendre du cacao, de
 * Côte d'Ivoire vers le Maroc ». Mène à /marche-africain/guichet avec la
 * question dans l'URL ; la page du guichet relit l'URL, ce composant sert
 * donc aussi bien en tête de la carte que sur le guichet lui-même.
 */
import { useZlecaf } from '~/composables/useZlecaf'

const props = withDefaults(defineProps<{
  sens?: 'vendre' | 'acheter'
  filiere?: string
  de?: string
  vers?: string
  /** Version compacte, sans titre (en tête de la carte). */
  compact?: boolean
}>(), { sens: 'vendre', filiere: '', de: '', vers: '', compact: false })

const { listerFilieres, carte } = useZlecaf()
const { data: filieres } = await useAsyncData('zlecaf-filieres', () => listerFilieres())
const { data: pays } = await useAsyncData('zlecaf-pays-liste', () => carte())

const filieresTriees = computed(() => [...(filieres.value ?? [])].sort((a, b) => a.nom.localeCompare(b.nom, 'fr')))
const paysTries = computed(() => [...(pays.value ?? [])].sort((a, b) => a.nom.localeCompare(b.nom, 'fr')))

const sens = ref(props.sens)
const filiere = ref(props.filiere)
const de = ref(props.de)
const vers = ref(props.vers)
watch(() => [props.sens, props.filiere, props.de, props.vers], () => {
  sens.value = props.sens
  filiere.value = props.filiere
  de.value = props.de
  vers.value = props.vers
})

const complet = computed(() => Boolean(filiere.value && de.value && vers.value && de.value !== vers.value))
const inverser = () => { [de.value, vers.value] = [vers.value, de.value] }
const valider = () => {
  if (!complet.value) return
  navigateTo({
    path: '/marche-africain/guichet',
    query: { sens: sens.value, filiere: filiere.value, de: de.value, vers: vers.value },
  })
}

const classeChamp = 'h-11 w-full min-w-0 rounded border border-af-bordure bg-af-surface px-3 text-[16px]/[1.4] text-af-encre focus:outline-2 focus:outline-af-chocolat'
</script>

<template>
  <form
    class="flex flex-col gap-4 rounded-lg border border-af-bordure bg-af-surface p-5"
    @submit.prevent="valider"
  >
    <p v-if="!compact" class="text-[14px]/[1.5] text-af-corps">
      Dites ce que vous voulez faire : le guichet montre le marché, qui contacter de chaque côté,
      les droits de douane et les annonces qui correspondent.
    </p>
    <div class="grid grid-cols-1 items-end gap-3 sm:grid-cols-[minmax(0,10rem)_minmax(0,1fr)]">
      <label class="flex min-w-0 flex-col gap-1">
        <span class="text-[13px]/[1.4] font-semibold text-af-encre">Je veux</span>
        <select v-model="sens" :class="classeChamp">
          <option value="vendre">vendre</option>
          <option value="acheter">acheter</option>
        </select>
      </label>
      <label class="flex min-w-0 flex-col gap-1">
        <span class="text-[13px]/[1.4] font-semibold text-af-encre">ce produit</span>
        <select v-model="filiere" :class="classeChamp" required>
          <option value="" disabled>Choisir…</option>
          <option v-for="f in filieresTriees" :key="f.slug" :value="f.slug">{{ f.nom }}</option>
        </select>
      </label>
    </div>
    <div class="grid grid-cols-1 items-end gap-3 sm:grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)_auto]">
      <label class="flex min-w-0 flex-col gap-1">
        <span class="text-[13px]/[1.4] font-semibold text-af-encre">de</span>
        <select v-model="de" :class="classeChamp" required>
          <option value="" disabled>Pays d’origine…</option>
          <option v-for="p in paysTries" :key="p.code_iso2" :value="p.code_iso2.toLowerCase()">{{ p.nom }}</option>
        </select>
      </label>
      <button
        type="button"
        class="hidden h-11 place-items-center rounded border border-af-bordure px-3 text-af-chocolat hover:border-af-chocolat sm:grid"
        title="Inverser les deux pays"
        aria-label="Inverser les deux pays"
        @click="inverser"
      >
        <font-awesome-icon icon="fa-solid fa-arrow-right-arrow-left" />
      </button>
      <label class="flex min-w-0 flex-col gap-1">
        <span class="text-[13px]/[1.4] font-semibold text-af-encre">vers</span>
        <select v-model="vers" :class="classeChamp" required>
          <option value="" disabled>Pays de destination…</option>
          <option v-for="p in paysTries" :key="p.code_iso2" :value="p.code_iso2.toLowerCase()">{{ p.nom }}</option>
        </select>
      </label>
      <AfricansBouton type="submit" icone="fa-solid fa-route" :desactive="!complet">Voir</AfricansBouton>
    </div>
    <p v-if="de && vers && de === vers" class="text-[13px]/[1.4] text-af-faux">Choisissez deux pays différents.</p>
  </form>
</template>
