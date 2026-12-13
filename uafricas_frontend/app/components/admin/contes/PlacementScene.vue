<script setup lang="ts">
/**
 * Placer les personnages et les détails cachés dans une scène (FR-034).
 *
 * La scène est affichée entière, ses trois couches empilées. Un clic pose le
 * personnage choisi (mode « personnages ») ou un nouveau détail (mode
 * « détails ») ; un élément posé se déplace en le faisant glisser. Les
 * positions sont relatives au plan médian, comme pour le joueur (R6). Pour un
 * détail, le cercle montre la zone que couvre sa tolérance.
 */
import type { DetailAdminAPI, PersonnageAdminAPI, SceneAdminAPI } from '~/composables/useAdminContes'
import { urlConte } from '~/composables/useContes'

type Placement = { personnage_id: string, u: number, v: number, echelle: number, miroir: boolean }

const placements = defineModel<Placement[]>('placements', { required: true })
const details = defineModel<DetailAdminAPI[]>('details', { required: true })
const props = defineProps<{ scene: SceneAdminAPI, repertoire: PersonnageAdminAPI[] }>()

const mode = ref<'personnages' | 'details'>('personnages')
const choisi = ref<string>('')
const detailActif = ref<number | null>(null)
const plan = ref<HTMLElement | null>(null)

const position = (e: PointerEvent | MouseEvent) => {
  const r = plan.value?.getBoundingClientRect()
  if (!r) return null
  const u = Math.min(1, Math.max(0, (e.clientX - r.left) / r.width))
  const v = Math.min(1, Math.max(0, (e.clientY - r.top) / r.height))
  return { u: Math.round(u * 1000) / 1000, v: Math.round(v * 1000) / 1000 }
}

const surClic = (e: MouseEvent) => {
  if (glisse.value) return
  const p = position(e)
  if (!p) return
  if (mode.value === 'personnages') {
    if (!choisi.value) return
    const existant = placements.value.find(x => x.personnage_id === choisi.value)
    if (existant) Object.assign(existant, p)
    else placements.value.push({ personnage_id: choisi.value, ...p, echelle: 1, miroir: false })
  }
  else {
    if (details.value.length >= 3) return
    details.value.push({ libelle: '', indice: '', indice_renforce: null, explication: '', ...p, tolerance: 6 })
    detailActif.value = details.value.length - 1
  }
}

// Glisser-déposer d'un élément déjà posé.
const glisse = ref(false)
let cible: { type: 'p' | 'd', index: number } | null = null
const debutGlisse = (e: PointerEvent, type: 'p' | 'd', index: number) => {
  cible = { type, index }
  glisse.value = false
  ;(e.target as Element).setPointerCapture(e.pointerId)
}
const pendantGlisse = (e: PointerEvent) => {
  if (!cible) return
  const p = position(e)
  if (!p) return
  glisse.value = true
  const objet = cible.type === 'p' ? placements.value[cible.index] : details.value[cible.index]
  if (objet) Object.assign(objet, p)
}
const finGlisse = () => {
  cible = null
  setTimeout(() => { glisse.value = false }, 0)
}

const nomPersonnage = (id: string) => props.repertoire.find(p => p.id === id)?.nom ?? 'Personnage'
const silhouette = (id: string) => props.repertoire.find(p => p.id === id)?.silhouette_url ?? null
const ratio = computed(() => props.scene.hauteur / props.scene.largeur)
</script>

<template>
  <div class="flex flex-col gap-3">
    <div class="flex flex-wrap items-center gap-3">
      <div class="join">
        <button type="button" class="btn join-item btn-sm" :class="mode === 'personnages' ? 'btn-active' : ''" @click="mode = 'personnages'">Personnages</button>
        <button type="button" class="btn join-item btn-sm" :class="mode === 'details' ? 'btn-active' : ''" @click="mode = 'details'">Détails cachés ({{ details.length }}/3)</button>
      </div>
      <select v-if="mode === 'personnages'" v-model="choisi" class="select select-bordered select-sm">
        <option value="">Choisir un personnage à poser…</option>
        <option v-for="p in repertoire" :key="p.id" :value="p.id">{{ p.nom }} — {{ p.trait }}</option>
      </select>
      <span class="text-xs opacity-70">
        {{ mode === 'personnages' ? 'Cliquez dans la scène pour poser ; faites glisser pour déplacer.' : 'Cliquez pour ajouter un détail ; faites glisser pour le déplacer.' }}
      </span>
    </div>

    <div
      ref="plan"
      class="relative w-full cursor-crosshair overflow-hidden rounded border border-base-300 bg-neutral select-none"
      :style="{ aspectRatio: `${scene.largeur} / ${scene.hauteur}` }"
      @click="surClic"
      @pointermove="pendantGlisse"
      @pointerup="finGlisse"
    >
      <img v-for="c in [scene.fond_url, scene.milieu_url, scene.avant_url]" v-show="c" :key="c ?? ''" :src="urlConte(c) ?? ''" alt="" class="pointer-events-none absolute inset-0 h-full w-full object-cover opacity-90" draggable="false">

      <div
        v-for="(p, i) in placements"
        :key="p.personnage_id"
        class="absolute cursor-move"
        :style="{ left: `${p.u * 100}%`, top: `${p.v * 100}%`, height: `${32 * p.echelle}%`, transform: `translate(-50%, -100%)${p.miroir ? ' scaleX(-1)' : ''}`, aspectRatio: '1 / 1' }"
        @pointerdown.stop="debutGlisse($event, 'p', i)"
        @click.stop
      >
        <img v-if="silhouette(p.personnage_id)" :src="urlConte(silhouette(p.personnage_id)) ?? ''" alt="" class="h-full w-full object-contain object-bottom outline-2 outline-primary" draggable="false">
        <span class="badge badge-primary badge-xs absolute -top-2 left-1/2 -translate-x-1/2 whitespace-nowrap">{{ nomPersonnage(p.personnage_id) }}</span>
      </div>

      <div
        v-for="(d, i) in details"
        :key="`d${i}`"
        class="absolute -translate-x-1/2 -translate-y-1/2 cursor-move rounded-full border-2 border-warning bg-warning/20"
        :class="detailActif === i ? 'border-error' : ''"
        :style="{ left: `${d.u * 100}%`, top: `${d.v * 100}%`, width: `${d.tolerance * 2}%`, height: `${(d.tolerance * 2) / ratio}%` }"
        @pointerdown.stop="debutGlisse($event, 'd', i); detailActif = i"
        @click.stop
      >
        <span class="badge badge-warning badge-xs absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2">{{ i + 1 }}</span>
      </div>
    </div>

    <div v-if="mode === 'personnages' && placements.length" class="overflow-x-auto">
      <table class="table table-xs">
        <thead><tr><th>Personnage</th><th>Position</th><th>Échelle</th><th>Miroir</th><th /></tr></thead>
        <tbody>
          <tr v-for="(p, i) in placements" :key="p.personnage_id">
            <td>{{ nomPersonnage(p.personnage_id) }}</td>
            <td class="tabular-nums">{{ p.u.toFixed(2) }} · {{ p.v.toFixed(2) }}</td>
            <td><input v-model.number="p.echelle" type="range" min="0.2" max="3" step="0.05" class="range range-xs w-32"> {{ p.echelle.toFixed(2) }}</td>
            <td><input v-model="p.miroir" type="checkbox" class="checkbox checkbox-xs"></td>
            <td><button type="button" class="btn btn-ghost btn-xs" @click="placements.splice(i, 1)">Retirer</button></td>
          </tr>
        </tbody>
      </table>
    </div>

    <div v-if="mode === 'details'" class="flex flex-col gap-3">
      <div v-for="(d, i) in details" :key="`f${i}`" class="grid gap-2 rounded border border-base-300 p-3 md:grid-cols-2" :class="detailActif === i ? 'border-error' : ''" @focusin="detailActif = i">
        <div class="flex items-center justify-between md:col-span-2">
          <span class="text-sm font-semibold">Détail {{ i + 1 }}</span>
          <button type="button" class="btn btn-ghost btn-xs" @click="details.splice(i, 1); detailActif = null">Retirer</button>
        </div>
        <input v-model="d.libelle" class="input input-bordered w-full input-xs" placeholder="Libellé révélé (ex. La calebasse)">
        <input v-model="d.indice" class="input input-bordered w-full input-xs" placeholder="Indice (ex. Trouvez l'abri des frelons)">
        <input v-model="d.indice_renforce" class="input input-bordered w-full input-xs" placeholder="Indice renforcé (après 5 essais)">
        <label class="flex items-center gap-2 text-xs">Tolérance <input v-model.number="d.tolerance" type="range" min="1" max="20" step="0.5" class="range range-xs w-32"> {{ d.tolerance }} %</label>
        <textarea v-model="d.explication" rows="2" class="textarea textarea-bordered w-full textarea-xs md:col-span-2" placeholder="Explication montrée une fois le détail trouvé" />
      </div>
    </div>
  </div>
</template>
