<template>
  <section class="rounded-lg border border-af-bordure p-5" aria-labelledby="titre-identification">
    <h3 id="titre-identification" class="text-[17px]/[1.4] font-bold text-af-encre">{{ t('compte.identification.titre') }}</h3>
    <p class="mt-1 text-[14px]/[1.5] text-af-corps">{{ t('compte.identification.intro') }}</p>

    <ol v-if="etat" class="mt-4 flex flex-col gap-2">
      <li v-for="n in NIVEAUX" :key="n.niveau" class="flex items-center gap-3 text-[14px]/[1.4]">
        <span class="size-2.5 shrink-0 rounded-full" :class="n.couleur" aria-hidden="true" />
        <span class="flex-1" :class="etat.niveau === n.niveau ? 'font-bold text-af-encre' : 'text-af-corps'">
          {{ t(`profil.identification.niveau_${n.niveau}`) }}
        </span>
        <span v-if="etat.niveau === n.niveau" class="text-[12px]/[1.4] font-semibold text-af-chocolat">
          {{ t('compte.identification.votre_niveau') }}
        </span>
      </li>
    </ol>
    <p v-else-if="erreur" role="alert" class="mt-4 text-[14px]/[1.4] text-af-faux">{{ erreur }}</p>

    <div v-if="etat" class="mt-5 border-t border-af-bordure pt-5">
      <!-- Validée -->
      <p v-if="etat.niveau === 3" class="text-[14px]/[1.5] text-af-corps">
        <font-awesome-icon icon="fa-solid fa-circle-check" class="me-1 text-af-vert" />
        {{ t('compte.identification.validee') }}
      </p>

      <!-- En attente -->
      <div v-else-if="etat.piece?.etat === 'en_attente'" class="flex flex-wrap items-center justify-between gap-3">
        <p class="text-[14px]/[1.5] text-af-corps">
          {{ t('compte.identification.en_attente', { date: formaterDate(etat.piece.created_at) }) }}
        </p>
        <AfricansBouton variante="secondaire" :desactive="enCours" @click="retirer">
          {{ t('compte.identification.retirer') }}
        </AfricansBouton>
      </div>

      <!-- Le numéro d'abord -->
      <div v-else-if="etat.niveau === 1" class="flex flex-wrap items-center justify-between gap-3">
        <p class="text-[14px]/[1.5] text-af-corps">{{ t('compte.identification.telephone_dabord') }}</p>
        <AfricansBouton variante="secondaire" icone="fa-solid fa-phone" @click="$emit('telephone')">
          {{ t('compte.identification.renseigner_numero') }}
        </AfricansBouton>
      </div>

      <p v-else-if="!etat.depot_ouvert" class="text-[14px]/[1.5] text-af-atone">{{ t('compte.identification.ferme') }}</p>

      <!-- Dépôt -->
      <form v-else class="flex flex-col gap-4" @submit.prevent="deposer">
        <p v-if="etat.piece?.etat === 'refusee'" role="status" class="rounded border border-af-faux/40 p-3 text-[14px]/[1.5] text-af-corps">
          <strong class="text-af-encre">{{ t('compte.identification.refusee') }}</strong> {{ etat.piece.motif_refus }}
        </p>
        <p v-else-if="etat.piece?.etat === 'caduque'" class="text-[14px]/[1.5] text-af-corps">{{ t('compte.identification.caduque') }}</p>

        <AfricansChamp v-model="typePiece" type="select" :libelle="t('compte.identification.type')" obligatoire>
          <option value="carte_identite">{{ t('compte.identification.carte_identite') }}</option>
          <option value="passeport">{{ t('compte.identification.passeport') }}</option>
        </AfricansChamp>

        <div class="grid gap-4 sm:grid-cols-2">
          <label v-for="face in faces" :key="face.cle" class="flex flex-col gap-2 text-[14px]/[1.4]">
            <span class="text-af-atone italic">
              {{ face.libelle }}<span v-if="face.cle === 'recto'" class="not-italic text-af-live"> *</span>
            </span>
            <input
              :key="`${face.cle}-${remise}`"
              type="file"
              accept="image/jpeg,image/png,image/webp,application/pdf"
              :required="face.cle === 'recto'"
              class="w-full min-w-0 rounded-md border border-af-bordure bg-af-surface text-[13px]/[1.4] text-af-corps file:me-3 file:border-0 file:bg-af-fond file:px-3 file:py-3 file:font-semibold file:text-af-encre"
              @change="choisir(face.cle, $event)"
            >
          </label>
        </div>

        <p class="text-[13px]/[1.5] text-af-atone">
          <font-awesome-icon icon="fa-solid fa-lock" class="me-1" />
          {{ t('compte.identification.confidentialite') }}
        </p>
        <p v-if="erreur" role="alert" class="text-[14px]/[1.4] text-af-faux">{{ erreur }}</p>
        <AfricansBouton type="submit" class="self-start" :desactive="enCours || !fichiers.recto">
          {{ enCours ? t('compte.identification.envoi') : t('compte.identification.envoyer') }}
        </AfricansBouton>
      </form>
    </div>
  </section>
</template>

<script setup lang="ts">
import type { NiveauIdentification } from '~/composables/useNiveauxIdentification'
import { useUserStore } from '~/stores/user'

/** Le membre voit son niveau, ce qui l'élève, et dépose sa pièce d'identité. */
defineEmits<{ telephone: [] }>()

interface MonEtat {
  niveau: NiveauIdentification
  depot_ouvert: boolean
  piece: { type_piece: string, etat: 'en_attente' | 'validee' | 'refusee' | 'caduque', motif_refus: string | null, created_at: string } | null
}

const NIVEAUX = [
  { niveau: 1, couleur: 'bg-af-atone-2' },
  { niveau: 2, couleur: 'bg-af-orange' },
  { niveau: 3, couleur: 'bg-af-vert' },
] as const
const TAILLE_MAX = 10 * 1024 * 1024

const { t } = useI18n()
const { formaterDate } = useFormatLocale()
const { definir } = useNiveauxIdentification()
const userStore = useUserStore()
const apiBase = useRuntimeConfig().public.apiBaseUrl as string

const etat = ref<MonEtat | null>(null)
const erreur = ref<string | null>(null)
const enCours = ref(false)
const typePiece = ref('carte_identite')
const fichiers = reactive<{ recto: File | null, verso: File | null }>({ recto: null, verso: null })
// Change la clé des champs fichier : le seul moyen de les vider.
const remise = ref(0)

const faces = computed(() => typePiece.value === 'passeport'
  ? [{ cle: 'recto' as const, libelle: t('compte.identification.page_photo') }]
  : [
      { cle: 'recto' as const, libelle: t('compte.identification.recto') },
      { cle: 'verso' as const, libelle: t('compte.identification.verso') },
    ])
watch(typePiece, () => { fichiers.verso = null })

const appeler = <T>(method: 'GET' | 'POST' | 'DELETE', body?: FormData) =>
  $fetch<{ data: T }>(`${apiBase}/api/identite`, {
    method, body, headers: { Authorization: `Bearer ${userStore.accessToken}` },
  })
const messageDe = (e: any): string =>
  String(e?.data?.error || t('compte.identification.echec')).replace(/^[^:]{1,25}: /, '')

const charger = async () => {
  try {
    etat.value = (await appeler<MonEtat>('GET')).data
    if (userStore.user) definir(userStore.user.id, etat.value.niveau)
  }
  catch (e) {
    erreur.value = messageDe(e)
  }
}
onMounted(charger)

const choisir = (face: 'recto' | 'verso', evt: Event) => {
  const fichier = (evt.target as HTMLInputElement).files?.[0] ?? null
  erreur.value = null
  if (fichier && fichier.size > TAILLE_MAX) {
    erreur.value = t('compte.identification.trop_lourd')
    fichiers[face] = null
    return
  }
  fichiers[face] = fichier
}

const agir = async (action: () => Promise<unknown>) => {
  enCours.value = true
  erreur.value = null
  try {
    await action()
    Object.assign(fichiers, { recto: null, verso: null })
    remise.value++
    await charger()
  }
  catch (e) {
    erreur.value = messageDe(e)
  }
  finally {
    enCours.value = false
  }
}
const deposer = () => agir(() => {
  const corps = new FormData()
  corps.append('type_piece', typePiece.value)
  if (fichiers.recto) corps.append('recto', fichiers.recto)
  if (fichiers.verso) corps.append('verso', fichiers.verso)
  return appeler('POST', corps)
})
const retirer = () => agir(() => appeler('DELETE'))
</script>
