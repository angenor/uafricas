<script setup lang="ts">
/**
 * Dépôt d'un document dans un coffre : PDF ou photo de 25 Mo au plus, un titre,
 * et s'il y a lieu l'année et la personne de l'arbre qu'il concerne.
 */
import { useCoffre, messageErreurCoffre, nomPersonne, tailleLisible, type PersonneRattachable } from '~/composables/useCoffre'

const props = defineProps<{ coffreId: string, personnes: PersonneRattachable[] }>()
const ouvert = defineModel<boolean>({ required: true })
const emit = defineEmits<{ depose: [] }>()

const TAILLE_MAX = 25 * 1024 * 1024
const { deposer } = useCoffre()

const vide = () => ({ titre: '', description: '', annee: '', personne_id: '' })
const form = ref(vide())
const fichier = ref<File | null>(null)
const envoi = ref(false)
const erreur = ref<string | null>(null)

watch(ouvert, (v) => {
  if (v) {
    form.value = vide()
    fichier.value = null
    erreur.value = null
  }
})

const choisir = (e: Event) => {
  const f = (e.target as HTMLInputElement).files?.[0] ?? null
  erreur.value = null
  if (f && f.size > TAILLE_MAX) {
    erreur.value = 'Fichier trop volumineux : 25 Mo au plus.'
    fichier.value = null
    return
  }
  fichier.value = f
  // Le nom du fichier, sans extension, sert de titre par défaut.
  if (f && !form.value.titre) form.value.titre = f.name.replace(/\.[^.]+$/, '').replace(/[_-]+/g, ' ').slice(0, 200)
}

const envoyer = async () => {
  if (!fichier.value) {
    erreur.value = 'Choisissez un fichier.'
    return
  }
  if (!form.value.titre.trim()) {
    erreur.value = 'Donnez un titre au document.'
    return
  }
  envoi.value = true
  erreur.value = null
  try {
    await deposer(props.coffreId, { ...form.value, fichier: fichier.value })
    ouvert.value = false
    emit('depose')
  }
  catch (e) {
    erreur.value = messageErreurCoffre(e)
  }
  finally {
    envoi.value = false
  }
}
</script>

<template>
  <AfricansModale v-model="ouvert" titre="Déposer un document" sous-titre="Chiffré dès l’envoi, visible des seuls membres du coffre" icone="fa-solid fa-cloud-arrow-up">
    <form class="flex flex-col gap-5" @submit.prevent="envoyer">
      <label class="flex cursor-pointer flex-col items-center gap-2 rounded border border-dashed border-af-bordure bg-af-fond p-6 text-center hover:border-af-chocolat">
        <font-awesome-icon icon="fa-solid fa-cloud-arrow-up" class="size-6 text-af-chocolat" />
        <span v-if="fichier" class="text-[15px]/[1.4] font-semibold text-af-encre">{{ fichier.name }} · {{ tailleLisible(fichier.size) }}</span>
        <span v-else class="text-[15px]/[1.4] font-semibold text-af-encre">Choisir un fichier</span>
        <span class="text-[13px]/[1.4] text-af-atone">PDF, JPEG, PNG ou WebP · 25 Mo au plus</span>
        <input type="file" accept="application/pdf,image/jpeg,image/png,image/webp" class="sr-only" @change="choisir">
      </label>
      <AfricansChamp v-model="form.titre" libelle="Titre" placeholder="Livre de famille, acte de naissance…" :maxlength="200" obligatoire />
      <div class="grid gap-5 sm:grid-cols-2">
        <AfricansChamp v-model="form.annee" libelle="Année" placeholder="1962" :maxlength="4" />
        <AfricansChamp v-model="form.personne_id" type="select" libelle="Personne de l’arbre" :aide="personnes.length ? undefined : 'Aucune personne dans vos arbres.'">
          <option value="">Aucune</option>
          <option v-for="p in personnes" :key="p.id" :value="p.id">
            {{ nomPersonne(p) }}<template v-if="p.naissance_annee"> ({{ p.naissance_annee }})</template>
          </option>
        </AfricansChamp>
      </div>
      <AfricansChamp v-model="form.description" type="textarea" libelle="Note" placeholder="Ce que contient le document, d’où il vient…" :maxlength="2000" :lignes="3" />
      <p v-if="erreur" role="alert" class="text-[14px]/[1.4] text-af-faux">{{ erreur }}</p>
    </form>
    <template #actions>
      <AfricansBouton variante="secondaire" @click="ouvert = false">Annuler</AfricansBouton>
      <AfricansBouton icone="fa-solid fa-lock" :desactive="envoi" :tourne="envoi" @click="envoyer">Déposer</AfricansBouton>
    </template>
  </AfricansModale>
</template>
