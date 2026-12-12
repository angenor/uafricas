<script setup lang="ts">
/**
 * Proposer une annonce pour le fil : texte, image, lien, dates (90 jours au
 * plus) et pays visés. L'aperçu se met à jour à la saisie ; l'annonce part en
 * relecture et ne paraît qu'une fois approuvée.
 */
import { usePartenariat, messageErreurPartenariat } from '~/composables/usePartenariat'

const props = defineProps<{ partenariatId: string, organisation: string, logoUrl: string | null }>()
const emit = defineEmits<{ enregistre: [], annuler: [] }>()

const { deposerPublicite } = usePartenariat()
const apiBase = useRuntimeConfig().public.apiBaseUrl as string

const jour = (decalage: number) => {
  const d = new Date()
  d.setDate(d.getDate() + decalage)
  return d.toISOString().slice(0, 10)
}

const form = reactive({
  titre: '',
  texte: '',
  lien_url: '',
  libelle_bouton: 'En savoir plus',
  date_debut: jour(1),
  date_fin: jour(30),
  toute_afrique: true,
  pays: [] as string[],
})
const image = ref<File | null>(null)
const apercuImage = ref<string | null>(null)
const envoi = ref(false)
const erreur = ref<string | null>(null)

const paysAfrique = ref<Array<{ id: string, nom: string }>>([])
const filtrePays = ref('')
onMounted(async () => {
  try {
    const r = await $fetch<{ data: Array<{ id: string, nom: string, continent?: string }> }>(`${apiBase}/api/pays`)
    paysAfrique.value = (r.data ?? []).filter(p => p.continent === 'Afrique').sort((a, b) => a.nom.localeCompare(b.nom, 'fr'))
  }
  catch { /* sans la liste, seule « toute l'Afrique » reste possible */ }
})
const paysFiltres = computed(() => {
  const f = filtrePays.value.trim().toLowerCase()
  return f ? paysAfrique.value.filter(p => p.nom.toLowerCase().includes(f)) : paysAfrique.value
})
const nomsChoisis = computed(() => paysAfrique.value.filter(p => form.pays.includes(p.id)).map(p => p.nom))

const duree = computed(() => {
  const ms = new Date(form.date_fin).getTime() - new Date(form.date_debut).getTime()
  return Number.isFinite(ms) ? Math.round(ms / 86400000) + 1 : 0
})

const choisirImage = (e: Event) => {
  const f = (e.target as HTMLInputElement).files?.[0] ?? null
  if (f && f.size > 15 * 1024 * 1024) {
    erreur.value = 'L’image dépasse 15 Mo.'
    return
  }
  image.value = f
  apercuImage.value = f ? URL.createObjectURL(f) : null
}

const lienComplet = computed(() => {
  const l = form.lien_url.trim()
  return !l || /^https?:\/\//i.test(l) ? l : `https://${l}`
})
const apercu = computed(() => ({
  id: 'apercu',
  titre: form.titre || 'Titre de l’annonce',
  texte: form.texte || 'Le texte de l’annonce paraît ici.',
  image_url: apercuImage.value,
  lien_url: lienComplet.value || 'https://exemple.org',
  libelle_bouton: form.libelle_bouton || 'En savoir plus',
  organisation: props.organisation,
  logo_url: props.logoUrl,
}))

const valider = (): string | null => {
  if (!form.titre.trim()) return 'Indiquez un titre.'
  if (!form.texte.trim()) return 'Rédigez le texte.'
  if (!form.lien_url.trim()) return 'Indiquez l’adresse du lien.'
  if (duree.value < 1 || duree.value > 91) return 'La diffusion dure de 1 à 90 jours.'
  if (!form.toute_afrique && !form.pays.length) return 'Choisissez au moins un pays.'
  return null
}

const envoyer = async () => {
  erreur.value = valider()
  if (erreur.value) return
  envoi.value = true
  try {
    await deposerPublicite({ ...form, partenariat_id: props.partenariatId }, image.value)
    emit('enregistre')
  }
  catch (e) {
    erreur.value = messageErreurPartenariat(e)
  }
  finally {
    envoi.value = false
  }
}
</script>

<template>
  <form class="grid gap-6 lg:grid-cols-[minmax(0,1fr)_320px]" novalidate @submit.prevent="envoyer">
    <div class="flex flex-col gap-4">
      <AfricansChamp v-model="form.titre" libelle="Titre" obligatoire :maxlength="90" />
      <AfricansChamp v-model="form.texte" type="textarea" libelle="Texte" obligatoire :maxlength="280" :lignes="3" />
      <div class="grid gap-4 sm:grid-cols-[minmax(0,1fr)_180px]">
        <AfricansChamp v-model="form.lien_url" type="url" libelle="Lien" obligatoire icone="fa-solid fa-link" placeholder="www.exemple.org/page" :maxlength="500" />
        <AfricansChamp v-model="form.libelle_bouton" libelle="Bouton" :maxlength="30" />
      </div>

      <div class="flex flex-col gap-2">
        <span class="text-[14px]/[1.4] text-af-atone italic">Image (facultative, format 1,91 : 1 conseillé)</span>
        <label class="flex cursor-pointer items-center gap-3 rounded-md border border-dashed border-af-bordure bg-af-surface p-3 hover:border-af-chocolat">
          <font-awesome-icon icon="fa-solid fa-image" class="size-5 text-af-atone-2" />
          <span class="truncate text-[14px]/[1.4] text-af-corps">{{ image ? image.name : 'Choisir une image JPEG, PNG ou WebP' }}</span>
          <input type="file" accept="image/jpeg,image/png,image/webp" class="sr-only" @change="choisirImage" />
        </label>
      </div>

      <div class="grid grid-cols-2 gap-4">
        <label class="flex flex-col gap-2">
          <span class="text-[14px]/[1.4] text-af-atone italic">Du</span>
          <input v-model="form.date_debut" type="date" :min="jour(0)" class="rounded-md border border-af-bordure bg-af-surface px-3 py-2.5 text-[15px] text-af-encre" />
        </label>
        <label class="flex flex-col gap-2">
          <span class="text-[14px]/[1.4] text-af-atone italic">Au</span>
          <input v-model="form.date_fin" type="date" :min="form.date_debut" class="rounded-md border border-af-bordure bg-af-surface px-3 py-2.5 text-[15px] text-af-encre" />
        </label>
      </div>
      <p class="-mt-2 text-[13px]/[1.4] tabular-nums" :class="duree > 90 || duree < 1 ? 'text-af-faux' : 'text-af-atone'">
        {{ duree }} jour{{ duree > 1 ? 's' : '' }} de diffusion · 90 au plus
      </p>

      <fieldset class="flex flex-col gap-3">
        <legend class="mb-2 text-[14px]/[1.4] text-af-atone italic">Qui la voit</legend>
        <label class="flex items-center gap-2 text-[15px]/[1.4] text-af-encre">
          <input v-model="form.toute_afrique" type="radio" :value="true" class="accent-af-chocolat" />Toute l’Afrique et la diaspora
        </label>
        <label class="flex items-center gap-2 text-[15px]/[1.4] text-af-encre">
          <input v-model="form.toute_afrique" type="radio" :value="false" class="accent-af-chocolat" />Les membres qui résident dans certains pays
        </label>
        <div v-if="!form.toute_afrique" class="flex flex-col gap-2 rounded-md border border-af-bordure bg-af-surface p-3">
          <input
            v-model="filtrePays"
            type="search"
            placeholder="Chercher un pays"
            aria-label="Chercher un pays"
            class="rounded border border-af-bordure bg-af-fond px-3 py-2 text-[14px] text-af-encre"
          />
          <div class="grid max-h-48 gap-1 overflow-y-auto sm:grid-cols-2">
            <label v-for="p in paysFiltres" :key="p.id" class="flex items-center gap-2 text-[14px]/[1.4] text-af-corps">
              <input v-model="form.pays" type="checkbox" :value="p.id" class="accent-af-chocolat" />{{ p.nom }}
            </label>
          </div>
          <p class="text-[13px]/[1.4] text-af-atone">
            {{ nomsChoisis.length ? nomsChoisis.join(', ') : 'Aucun pays choisi' }}
          </p>
        </div>
      </fieldset>

      <p v-if="erreur" role="alert" class="flex items-center gap-2 text-[14px]/[1.4] text-af-faux">
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" />{{ erreur }}
      </p>
      <div class="flex justify-end gap-3">
        <AfricansBouton variante="secondaire" @click="emit('annuler')">Annuler</AfricansBouton>
        <AfricansBouton type="submit" :desactive="envoi" :tourne="envoi" :icone="envoi ? 'fa-solid fa-spinner' : 'fa-solid fa-paper-plane'">
          Envoyer en relecture
        </AfricansBouton>
      </div>
    </div>

    <aside class="flex flex-col gap-2">
      <p class="text-[14px]/[1.4] text-af-atone italic">Aperçu dans le fil</p>
      <PartenairesCartePublicite :publicite="apercu" apercu />
    </aside>
  </form>
</template>
