<script setup lang="ts">
/** « Dans ma langue » : dire ou écrire le résumé d'un travail. Il paraît quand l'auteur a dit oui. */
import type { FicheLibrafrica } from '~/composables/useLibrafrica'

const SECONDES = 60
const { t } = useI18n()
const { lien } = useLibrafrica()
const { donnerVoix, nomLangue } = useLectureLibrafrica()
const { messageErreur } = useDepotLibrafrica()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const fiche = shallowRef<FicheLibrafrica | null>(null)
const langue = ref('wo')
const autre = ref('')
const texte = ref('')
const erreur = ref('')
const enCours = ref(false)
const fait = ref<'' | 'acceptee' | 'attente'>('')

const secondes = ref<number | null>(null)
const son = shallowRef<Blob | null>(null)
const ecoute = ref('')
let magneto: MediaRecorder | null = null
let minuterie: ReturnType<typeof setInterval> | undefined
function oublier() { if (ecoute.value) URL.revokeObjectURL(ecoute.value); ecoute.value = ''; son.value = null }
async function enregistrer() {
  if (magneto?.state === 'recording') { magneto.stop(); return }
  erreur.value = ''
  try {
    const flux = await navigator.mediaDevices.getUserMedia({ audio: true })
    const morceaux: Blob[] = []
    const m = magneto = new MediaRecorder(flux)
    m.ondataavailable = (ev) => { if (ev.data.size) morceaux.push(ev.data) }
    m.onstop = () => {
      flux.getTracks().forEach(p => p.stop())
      clearInterval(minuterie)
      secondes.value = null
      if (!morceaux.length) return
      son.value = new Blob(morceaux, { type: m.mimeType || 'audio/webm' })
      ecoute.value = URL.createObjectURL(son.value)
    }
    oublier()
    m.start()
    secondes.value = 0
    minuterie = setInterval(() => { secondes.value = (secondes.value ?? 0) + 1; if (secondes.value >= SECONDES && m.state === 'recording') m.stop() }, 1000)
  }
  catch { erreur.value = t('librafrica.langue.sans_micro') }
}
onBeforeUnmount(() => { if (magneto?.state === 'recording') magneto.stop(); clearInterval(minuterie); oublier() })
watch(() => fiche.value?.id, () => { fait.value = ''; erreur.value = '' })

async function donner() {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  if (!son.value && !texte.value.trim()) { erreur.value = t('librafrica.langue.manque'); return }
  if (langue.value === 'autre' && !autre.value.trim()) { erreur.value = t('librafrica.langue.manque_langue'); return }
  erreur.value = ''
  enCours.value = true
  const f = new FormData()
  f.append('langue', langue.value === 'autre' ? autre.value.trim() : langue.value)
  f.append('texte', texte.value)
  if (son.value) f.append('son', son.value, 'voix')
  try { fait.value = (await donnerVoix(fiche.value!.id, f)).acceptee ? 'acceptee' : 'attente'; texte.value = ''; oublier() }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
useHead({ title: () => `${t('librafrica.activites.nom.langue')} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.activites.texte.langue') })
</script>

<template>
  <LibrafricaEnTete cle="langue" etapes :titre="t('librafrica.activites.nom.langue')" :texte="t('librafrica.langue.texte')">
    <LibrafricaChoisirTitre v-slot="{ fiche: lu }" vue="langue" @fiche="fiche = $event">
      <p v-if="!lu.trouve" class="text-[19px]">{{ t('librafrica.langue.sans_resume') }}</p>
      <template v-else>
        <p class="mb-[22px] rounded-lg bg-af-sable px-5 py-[18px] font-(family-name:--font-af-titre) text-[20px] leading-[1.35] md:px-7 md:py-6">{{ lu.probleme }} {{ lu.trouve }}</p>
        <div v-if="fait" aria-live="polite">
          <p class="text-[20px]"><b>{{ t('librafrica.vrai.merci') }}</b> {{ t(`librafrica.langue.${fait}`) }}</p>
          <div class="mt-5 flex flex-wrap gap-3"><NuxtLink :to="lien(lu)" :class="BOUTON_PLEIN_LIBRAFRICA">{{ t('librafrica.activites.voir_travail') }}</NuxtLink><button type="button" :class="BOUTON_LIBRAFRICA" @click="fait = ''">{{ t('librafrica.langue.autre_langue') }}</button></div>
        </div>
        <form v-else novalidate @submit.prevent="donner">
          <label :class="INTITULE_LIBRAFRICA">{{ t('librafrica.langue.votre') }}<select v-model="langue" :class="CHAMP_LIBRAFRICA"><option v-for="l in LANGUES_VOIX_LIBRAFRICA" :key="l" :value="l">{{ nomLangue(l) }}</option><option value="autre">{{ t('librafrica.langue.une_autre') }}</option></select></label>
          <label v-if="langue === 'autre'" class="mt-4" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.langue.laquelle') }}<input v-model="autre" maxlength="60" :class="CHAMP_LIBRAFRICA"></label>
          <button type="button" class="mt-[18px]" :class="BOUTON_PLEIN_LIBRAFRICA" @click="enregistrer"><LibrafricaIcone nom="langue" class="size-5" />{{ secondes !== null ? t('librafrica.langue.arreter', { s: SECONDES - secondes }) : t(son ? 'librafrica.langue.recommencer' : 'librafrica.langue.enregistrer') }}</button>
          <audio v-if="ecoute" :src="ecoute" controls class="mt-3.5 w-full" />
          <label class="mt-5" :class="INTITULE_LIBRAFRICA">{{ t('librafrica.langue.ecrivez') }}<textarea v-model="texte" rows="3" maxlength="900" :class="CHAMP_LIBRAFRICA" /></label>
          <p v-if="erreur" role="alert" class="mt-4 font-semibold text-af-faux">{{ erreur }}</p>
          <button class="mt-[18px]" :class="BOUTON_LIBRAFRICA" :disabled="enCours || secondes !== null">{{ t('librafrica.langue.donner') }}</button>
        </form>
      </template>
    </LibrafricaChoisirTitre>
  </LibrafricaEnTete>
</template>
