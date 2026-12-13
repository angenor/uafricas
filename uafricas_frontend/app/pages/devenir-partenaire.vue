<script setup lang="ts">
/**
 * Demande de partenariat (bailleur, sponsor, contributeur, associé). La demande
 * part en examen ; une fois acceptée, l'organisation paraît sur la page des
 * partenaires et peut proposer des annonces dans le fil depuis son espace.
 *
 * Le formulaire visait jusqu'ici une route qui n'existait pas : toute demande
 * échouait. Il passe sur le gabarit de la refonte.
 */
import {
  usePartenariat, TYPES_PARTENARIAT, TYPES_ORGANISATION, messageErreurPartenariat,
  type DemandePartenariat,
} from '~/composables/usePartenariat'

definePageMeta({ layout: false })
const { t } = useI18n()
useHead({
  title: () => t('projets.partenaire.meta_titre'),
  meta: [{
    name: 'description',
    content: 'Bailleur, sponsor, contributeur ou associé : proposez un partenariat à AfricanS.',
  }],
})

const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { demanderPartenariat } = usePartenariat()
const apiBase = useRuntimeConfig().public.apiBaseUrl as string

const form = reactive<DemandePartenariat>({
  type_partenariat: '',
  description_partenariat: '',
  denomination: '',
  type_organisation: '',
  description_organisation: '',
  numero_registre: '',
  pays: '',
  ville: '',
  adresse: '',
  email: '',
  telephone: '',
  site_web: '',
})
const logo = ref<File | null>(null)
const apercuLogo = ref<string | null>(null)
const document = ref<File | null>(null)
const pays = ref<Array<{ id: string, nom: string, continent?: string }>>([])

const envoi = ref(false)
const erreur = ref<string | null>(null)
const envoyee = ref(false)

onMounted(async () => {
  try {
    const r = await $fetch<{ data: Array<{ id: string, nom: string, continent?: string }> }>(`${apiBase}/api/pays`)
    pays.value = (r.data ?? []).sort((a, b) => a.nom.localeCompare(b.nom, 'fr'))
  }
  catch { /* liste vide : le champ reste facultatif */ }
})
const paysAfrique = computed(() => pays.value.filter(p => p.continent === 'Afrique'))
const paysAilleurs = computed(() => pays.value.filter(p => p.continent !== 'Afrique'))

const choisirLogo = (e: Event) => {
  const f = (e.target as HTMLInputElement).files?.[0] ?? null
  if (f && f.size > 5 * 1024 * 1024) {
    erreur.value = t('projets.partenaire.erreurs.logo_trop_lourd')
    return
  }
  logo.value = f
  apercuLogo.value = f ? URL.createObjectURL(f) : null
}
const choisirDocument = (e: Event) => {
  const f = (e.target as HTMLInputElement).files?.[0] ?? null
  if (f && f.size > 10 * 1024 * 1024) {
    erreur.value = t('projets.partenaire.erreurs.document_trop_lourd')
    return
  }
  document.value = f
}

const valider = (): string | null => {
  if (!form.type_partenariat) return 'Choisissez le type de partenariat.'
  if (!form.description_partenariat.trim()) return 'Décrivez le partenariat envisagé.'
  if (!form.denomination.trim()) return 'Indiquez le nom de l’organisation.'
  if (!form.email.trim() && !form.telephone.trim()) return 'Indiquez un e-mail ou un téléphone de contact.'
  return null
}

const envoyer = async () => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  erreur.value = valider()
  if (erreur.value) return
  envoi.value = true
  try {
    await demanderPartenariat(form, logo.value, document.value)
    envoyee.value = true
    window.scrollTo({ top: 0, behavior: 'smooth' })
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
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Partenaires et bailleurs', vers: '/a-propos/partenaires' }, { libelle: 'Devenir partenaire' }]" />
    </template>

    <div v-if="envoyee" class="flex flex-col items-start gap-4 rounded-lg border border-af-bordure bg-af-surface p-8">
      <font-awesome-icon icon="fa-solid fa-circle-check" class="size-8 text-af-vert" />
      <h1 class="text-[26px]/[1.2] text-af-encre">Demande envoyée</h1>
      <p class="max-w-prose text-[15px]/[1.5] text-af-corps">
        L’équipe examine votre demande et vous répond. Vous suivez son état dans votre espace
        partenaire ; une fois acceptée, vous pourrez y proposer des annonces pour le fil d’actualité.
      </p>
      <div class="flex flex-wrap gap-3">
        <AfricansBouton vers="/mon-compte/partenariat">Mon espace partenaire</AfricansBouton>
        <AfricansBouton variante="secondaire" vers="/a-propos/partenaires">Voir les partenaires</AfricansBouton>
      </div>
    </div>

    <form v-else class="flex flex-col gap-8" novalidate @submit.prevent="envoyer">
      <header class="max-w-prose">
        <h1 class="text-[32px]/[1.15] text-af-encre">Devenir partenaire</h1>
        <p class="mt-3 text-[16px]/[1.5] text-af-corps">
          Bailleur, sponsor, contributeur ou associé : présentez votre organisation et ce que vous
          envisagez. L’équipe examine chaque demande avant de l’afficher.
        </p>
        <p v-if="!userStore.isAuthenticated" class="mt-3 rounded border border-af-bordure bg-af-fond px-4 py-3 text-[14px]/[1.5] text-af-corps">
          Il faut un compte AfricanS pour envoyer la demande : c’est lui qui donne accès à l’espace partenaire.
        </p>
      </header>

      <fieldset class="flex flex-col gap-4">
        <legend class="mb-3 text-[20px]/[1.3] text-af-encre">Le partenariat</legend>
        <div class="grid gap-3 sm:grid-cols-2">
          <label
            v-for="t in TYPES_PARTENARIAT"
            :key="t.value"
            class="flex cursor-pointer gap-3 rounded border p-4"
            :class="form.type_partenariat === t.value ? 'border-af-chocolat bg-af-chocolat/5' : 'border-af-bordure bg-af-surface'"
          >
            <input v-model="form.type_partenariat" type="radio" :value="t.value" class="mt-1 accent-af-chocolat" />
            <span>
              <span class="block text-[15px]/[1.3] font-semibold text-af-encre">{{ t.label }}</span>
              <span class="mt-0.5 block text-[13px]/[1.4] text-af-atone">{{ t.description }}</span>
            </span>
          </label>
        </div>
        <AfricansChamp
          v-model="form.description_partenariat"
          type="textarea"
          libelle="Ce que vous envisagez"
          placeholder="Programmes à financer, événements à soutenir, contenus à apporter…"
          obligatoire
          :maxlength="3000"
        />
      </fieldset>

      <fieldset class="flex flex-col gap-4">
        <legend class="mb-3 text-[20px]/[1.3] text-af-encre">L’organisation</legend>
        <div class="grid gap-4 sm:grid-cols-2">
          <AfricansChamp v-model="form.denomination" libelle="Nom" obligatoire :maxlength="350" />
          <AfricansChamp v-model="form.type_organisation" type="select" libelle="Type d’organisation">
            <option value="">Choisir…</option>
            <option v-for="t in TYPES_ORGANISATION" :key="t" :value="t">{{ t }}</option>
          </AfricansChamp>
        </div>
        <AfricansChamp v-model="form.description_organisation" type="textarea" libelle="Présentation" :lignes="3" :maxlength="2000" />
        <AfricansChamp v-model="form.numero_registre" libelle="Numéro d’enregistrement (registre, agrément)" :maxlength="150" />

        <div class="grid gap-4 sm:grid-cols-2">
          <div class="flex flex-col gap-2">
            <span class="text-[14px]/[1.4] text-af-atone italic">Logo (JPEG, PNG ou WebP, 5 Mo)</span>
            <label class="flex cursor-pointer items-center gap-3 rounded-md border border-dashed border-af-bordure bg-af-surface p-3 hover:border-af-chocolat">
              <img v-if="apercuLogo" :src="apercuLogo" alt="" class="size-12 object-contain" />
              <font-awesome-icon v-else icon="fa-solid fa-image" class="size-6 text-af-atone-2" />
              <span class="text-[14px]/[1.4] text-af-corps">{{ logo ? logo.name : 'Choisir un fichier' }}</span>
              <input type="file" accept="image/jpeg,image/png,image/webp" class="sr-only" @change="choisirLogo" />
            </label>
          </div>
          <div class="flex flex-col gap-2">
            <span class="text-[14px]/[1.4] text-af-atone italic">Document légal (PDF ou image, 10 Mo)</span>
            <label class="flex cursor-pointer items-center gap-3 rounded-md border border-dashed border-af-bordure bg-af-surface p-3 hover:border-af-chocolat">
              <font-awesome-icon icon="fa-solid fa-file-pdf" class="size-6 text-af-atone-2" />
              <span class="truncate text-[14px]/[1.4] text-af-corps">{{ document ? document.name : 'Statuts, registre, agrément' }}</span>
              <input type="file" accept="application/pdf,image/jpeg,image/png" class="sr-only" @change="choisirDocument" />
            </label>
            <span class="text-[12px]/[1.4] text-af-atone">Lu par l’équipe seulement, pour vérifier l’organisation.</span>
          </div>
        </div>
      </fieldset>

      <fieldset class="flex flex-col gap-4">
        <legend class="mb-3 text-[20px]/[1.3] text-af-encre">Où vous joindre</legend>
        <div class="grid gap-4 sm:grid-cols-2">
          <AfricansChamp v-model="form.pays" type="select" libelle="Pays">
            <option value="">Choisir…</option>
            <optgroup label="Afrique">
              <option v-for="p in paysAfrique" :key="p.id" :value="p.nom">{{ p.nom }}</option>
            </optgroup>
            <optgroup label="Ailleurs">
              <option v-for="p in paysAilleurs" :key="p.id" :value="p.nom">{{ p.nom }}</option>
            </optgroup>
          </AfricansChamp>
          <AfricansChamp v-model="form.ville" libelle="Ville" :maxlength="200" />
        </div>
        <AfricansChamp v-model="form.adresse" libelle="Adresse" :maxlength="300" />
        <div class="grid gap-4 sm:grid-cols-2">
          <AfricansChamp v-model="form.email" type="email" libelle="E-mail" icone="fa-solid fa-envelope" />
          <AfricansChamp v-model="form.telephone" type="tel" libelle="Téléphone" icone="fa-solid fa-phone" :maxlength="30" />
        </div>
        <AfricansChamp v-model="form.site_web" type="url" libelle="Site web" icone="fa-solid fa-globe" placeholder="www.exemple.org" :maxlength="500" />
      </fieldset>

      <p v-if="erreur" role="alert" class="flex items-center gap-2 text-[14px]/[1.4] text-af-faux">
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" />{{ erreur }}
      </p>

      <div class="flex flex-wrap justify-end gap-3">
        <AfricansBouton
          type="submit"
          :desactive="envoi"
          :tourne="envoi"
          :icone="envoi ? 'fa-solid fa-spinner' : 'fa-solid fa-paper-plane'"
        >
          {{ userStore.isAuthenticated ? 'Envoyer la demande' : 'Se connecter pour envoyer' }}
        </AfricansBouton>
      </div>
    </form>

    <template #rail>
      <AfricansPanneau titre="Comment ça se passe" icone="fa-solid fa-handshake">
        <ol class="flex flex-col gap-3 text-[14px]/[1.5] text-af-corps">
          <li><span class="font-semibold text-af-encre">1.</span> Vous envoyez la demande.</li>
          <li><span class="font-semibold text-af-encre">2.</span> L’équipe l’examine et vous répond dans votre espace.</li>
          <li><span class="font-semibold text-af-encre">3.</span> Acceptée, votre organisation paraît sur la page des partenaires.</li>
          <li><span class="font-semibold text-af-encre">4.</span> Vous proposez des annonces pour le fil, relues avant diffusion.</li>
        </ol>
      </AfricansPanneau>
    </template>
  </NuxtLayout>
</template>
