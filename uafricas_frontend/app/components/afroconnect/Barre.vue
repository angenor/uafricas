<script setup lang="ts">
import { CLE_REACTIONS_FIL, RESUME_VIDE, type ResumeReactions } from '~/utils/reactionsFil'

/** Réagir, taguer, partager : la même barre sous une fiche et sous les murs de rencontres et de mercis. */
const props = defineProps<{ avis: AvisCarte, resume?: ResumeReactions, tags?: number }>()
const { x, compteRequis, lienAvis, ouQuand, appel } = useAfroconnect()
const resume = ref<ResumeReactions>(props.resume ?? { ...RESUME_VIDE })
watch(() => props.resume, (r) => { if (r) resume.value = r })
provide(CLE_REACTIONS_FIL, { cible: { type: 'avis_recherche', id: props.avis.id }, sobre: props.avis.nature === 'merci' ? 'merci' : 'personne', resume })
const tague = ref(false)
const partage = ref(false)
const envoyes = ref(props.tags ?? 0)
const taguer = () => { if (compteRequis()) tague.value = true }
const ailleurs = () => { tague.value = false; partage.value = true; appel('POST', `/public/${props.avis.slug}/partage`).catch(() => {}) }
</script>

<template>
  <div class="vbr">
    <FilReactionsCarte />
    <button type="button" class="b" :title="x('taguer.bouton')" @click="taguer"><MarcheAzmIcone nom="tag" />{{ envoyes ? x('taguer.n', { n: envoyes }, envoyes) : x('taguer.bouton') }}</button>
    <button type="button" class="b" :title="x('avis.partager')" @click="ailleurs"><MarcheAzmIcone nom="share" />{{ x('avis.partager') }}</button>
    <AfroconnectTaguer v-if="tague" v-model="tague" :avis="avis" @envoye="n => envoyes += n" @ailleurs="ailleurs" />
    <AfricansModalePartage :is-open="partage" :titre="x('avis.partager_titre')" sans-mur :url="lienAvis(avis)" :texte-partage="x(`avis.partage_${avis.nature}`, { nom: avis.nom, ou: ouQuand(avis) })" type-objet="avis_recherche" :objet-id="avis.id" @close="partage = false">{{ x('avis.partage_aide') }}</AfricansModalePartage>
  </div>
</template>
