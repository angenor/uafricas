<script setup lang="ts">
import { useArbreGenealogique } from '~/composables/useArbreGenealogique'
import type { Heritier } from '~/mocks/arbre-genealogique'

/**
 * « Tout vous appartient » : emporter l'arbre, choisir qui en héritera, tout
 * effacer. L'effacement est réel et définitif : il demande un mot écrit, et le
 * serveur le vérifie aussi.
 */
definePageMeta({ middleware: 'auth', layout: false })

const { t } = useI18n()
useHead({ title: () => t('arbre.donnees.titre_page') })

const { exporterArbre, effacerArbre, obtenirHeritier, designerHeritier, retirerHeritier } = useArbreGenealogique()

const erreur = ref('')
const enCours = ref<'json' | 'gedcom' | 'heritier' | 'effacer' | null>(null)

async function agir(action: NonNullable<typeof enCours.value>, faire: () => Promise<void>) {
  if (enCours.value) return
  enCours.value = action
  erreur.value = ''
  try {
    await faire()
  } catch (e: any) {
    erreur.value = e?.data?.error || t('arbre.donnees.erreur')
  } finally {
    enCours.value = null
  }
}

// ─── Emporter ─────────────────────────────────────────────────────────────

const emporter = (format: 'json' | 'gedcom') => agir(format, async () => {
  const adresse = URL.createObjectURL(await exporterArbre(format))
  const lien = document.createElement('a')
  lien.href = adresse
  lien.download = format === 'gedcom' ? 'mon-arbre.ged' : 'mon-arbre.json'
  lien.click()
  setTimeout(() => URL.revokeObjectURL(adresse), 1000)
})

// ─── Héritier ─────────────────────────────────────────────────────────────

const heritier = ref<Heritier | null>(null)
const modifie = ref(false)
const nom = ref('')
const email = ref('')

function modifier() {
  nom.value = heritier.value?.nom ?? ''
  email.value = heritier.value?.email ?? ''
  modifie.value = true
}

const choisir = () => agir('heritier', async () => {
  heritier.value = (await designerHeritier(nom.value, email.value)).data?.heritier ?? null
  modifie.value = false
})

const retirer = () => agir('heritier', async () => {
  await retirerHeritier()
  heritier.value = null
  nom.value = ''
  email.value = ''
})

onMounted(async () => {
  heritier.value = await obtenirHeritier().then(r => r.data?.heritier ?? null).catch(() => null)
})

// ─── Effacer ──────────────────────────────────────────────────────────────

/** Le mot attendu par le serveur : le même dans toutes les langues. */
const MOT = 'EFFACER'
const mot = ref('')

const effacer = () => agir('effacer', async () => {
  await effacerArbre(mot.value.trim())
  await navigateTo('/arbre-genealogique')
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <AfricansBandeauModule titre="Rootstree" :sous-titre="t('arbre.donnees.sous_titre')" />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Rootstree', vers: '/arbre-genealogique' }, { libelle: t('arbre.donnees.titre') }]" />
    </template>

    <div class="flex flex-col gap-6">
      <p v-if="erreur" role="alert" class="rounded-lg border border-af-faux bg-af-surface p-4 text-af-faux">
        <font-awesome-icon icon="fa-solid fa-triangle-exclamation" /> {{ erreur }}
      </p>

      <AfricansPanneau :titre="t('arbre.donnees.emporter')" icone="fa-solid fa-download">
        <p class="text-af-corps">{{ t('arbre.donnees.emporter_texte') }}</p>
        <div class="mt-4 flex flex-wrap gap-3">
          <AfricansBouton :desactive="enCours !== null" @click="emporter('json')">
            {{ t('arbre.donnees.fichier_complet') }}
          </AfricansBouton>
          <AfricansBouton variante="secondaire" :desactive="enCours !== null" @click="emporter('gedcom')">
            {{ t('arbre.donnees.fichier_gedcom') }}
          </AfricansBouton>
        </div>
      </AfricansPanneau>

      <AfricansPanneau :titre="t('arbre.donnees.heritier')" icone="fa-solid fa-user-check">
        <p class="text-af-corps">{{ t('arbre.donnees.heritier_texte') }}</p>
        <div v-if="heritier && !modifie" class="mt-4 flex flex-wrap items-center gap-3">
          <p class="me-auto"><strong>{{ heritier.nom }}</strong><br><span class="text-[14px] text-af-atone">{{ heritier.email }}</span></p>
          <AfricansBouton variante="secondaire" :desactive="enCours !== null" @click="modifier">{{ t('arbre.donnees.changer') }}</AfricansBouton>
          <AfricansBouton variante="secondaire" :desactive="enCours !== null" @click="retirer">{{ t('arbre.donnees.retirer') }}</AfricansBouton>
        </div>
        <form v-else class="mt-4 grid gap-4 sm:grid-cols-2" @submit.prevent="choisir">
          <label class="text-[14px] font-bold">
            {{ t('arbre.donnees.nom') }}
            <input v-model="nom" required maxlength="255" autocomplete="off" class="mt-1 h-11 w-full rounded-lg border border-af-bordure bg-af-surface px-4 text-base font-normal focus:outline-2 focus:outline-af-chocolat">
          </label>
          <label class="text-[14px] font-bold">
            {{ t('arbre.donnees.email') }}
            <input v-model="email" type="email" required maxlength="255" autocomplete="off" class="mt-1 h-11 w-full rounded-lg border border-af-bordure bg-af-surface px-4 text-base font-normal focus:outline-2 focus:outline-af-chocolat">
          </label>
          <div class="sm:col-span-2">
            <AfricansBouton type="submit" :desactive="enCours !== null">{{ t('arbre.donnees.choisir') }}</AfricansBouton>
          </div>
        </form>
      </AfricansPanneau>

      <AfricansPanneau :titre="t('arbre.donnees.effacer')" icone="fa-solid fa-trash">
        <p class="text-af-corps">{{ t('arbre.donnees.effacer_texte') }}</p>
        <form class="mt-4 flex flex-wrap items-end gap-3" @submit.prevent="effacer">
          <label class="text-[14px] font-bold">
            {{ t('arbre.donnees.effacer_mot', { mot: MOT }) }}
            <input v-model="mot" autocomplete="off" autocapitalize="characters" class="mt-1 h-11 w-full rounded-lg border border-af-bordure bg-af-surface px-4 text-base font-normal focus:outline-2 focus:outline-af-faux">
          </label>
          <button
            type="submit"
            :disabled="mot.trim() !== MOT || enCours !== null"
            class="h-11 rounded-lg bg-af-faux px-6 font-bold text-white transition hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-faux disabled:opacity-50"
          >
            {{ t(enCours === 'effacer' ? 'arbre.donnees.effacement' : 'arbre.donnees.effacer_tout') }}
          </button>
        </form>
      </AfricansPanneau>
    </div>
  </NuxtLayout>
</template>
