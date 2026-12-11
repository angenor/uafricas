<script setup lang="ts">
import { iconeNotification, cleTypeNotification } from '~/mocks/notifications'

/**
 * Notifications : la page complète derrière la cloche.
 *
 * Le lien « Voir toutes les notifications » du menu déroulant pointait sur
 * `/notifications`, qui n'existait pas : 404 à chaque clic. La cloche, elle,
 * n'affiche que les premières.
 *
 * Aucun endpoint neuf : la même route paginée que la cloche, avec en plus le
 * filtre par type que l'API accepte déjà (`?type=`) et qui n'était exploité
 * nulle part.
 */
definePageMeta({ middleware: 'auth', layout: false })

const { t } = useI18n()
const { formaterDate } = useFormatLocale()

useHead({ title: () => t('social.notifications.titre_page') })

interface Notification {
  id: string
  type: string
  type_: string
  message: string
  message_cle?: string
  lien_action?: string | null
  lu: boolean
  created_at: string
}

const { nbNonLues, compteurNonLues, listerNotifications, marquerLue, toutMarquerLu } = useNotifications()

const notifications = ref<Notification[]>([])
const chargement = ref(false)
const page = ref(1)
const typeFiltre = ref('')
const finDeListe = ref(false)

/** Types rencontrés au fil des chargements, pour le filtre du rail. La liste
 *  de TOUS les types émissibles (plus de soixante, cf. `TYPES_NOTIFICATION`)
 *  ferait un rail interminable, dont la plupart des entrées mèneraient à une
 *  liste vide : on ne propose que ce que le membre a effectivement reçu. Le
 *  libellé passe par `cleTypeNotification` (type inconnu ⇒ « Notification »). */
const typesVus = ref<string[]>([])
const typesFiltre = computed(() =>
  [...typesVus.value].sort((a, b) => t(cleTypeNotification(a)).localeCompare(t(cleTypeNotification(b)))),
)

const charger = async (reinitialiser = false) => {
  if (reinitialiser) {
    page.value = 1
    finDeListe.value = false
    notifications.value = []
  }
  chargement.value = true
  try {
    const r = await listerNotifications(page.value, typeFiltre.value || undefined)
    if (r.success && r.data) {
      // Le filtre `?type=` ne vise que le magasin générique : les items
      // d'Africonnect, fusionnés côté client, sont filtrés ici.
      const lot = typeFiltre.value ? r.data.filter(n => n.type_ === typeFiltre.value) : r.data
      for (const n of lot) if (!typesVus.value.includes(n.type_)) typesVus.value.push(n.type_)
      notifications.value = reinitialiser ? lot : [...notifications.value, ...lot]
      // Le backend ne renvoie pas de total : une page vide signale la fin.
      finDeListe.value = r.data.length === 0
    }
  }
  finally {
    chargement.value = false
  }
}

const chargerPlus = () => {
  page.value += 1
  charger()
}

const ouvrir = async (n: Notification) => {
  if (!n.lu) {
    await marquerLue(n.id, (n as { source?: 'arbre' | 'africonnect' }).source)
    n.lu = true
  }
  if (n.lien_action) navigateTo(n.lien_action)
}

const toutLire = async () => {
  await toutMarquerLu()
  notifications.value = notifications.value.map(n => ({ ...n, lu: true }))
}

watch(typeFiltre, () => charger(true))

onMounted(() => {
  compteurNonLues()
  charger(true)
})

const dateRelative = (iso: string): string => {
  const minutes = Math.floor((Date.now() - new Date(iso).getTime()) / 60000)
  if (minutes < 1) return t('commun.temps.a_l_instant')
  if (minutes < 60) return t('social.temps.il_y_a_minutes', { n: minutes })
  const heures = Math.floor(minutes / 60)
  if (heures < 24) return t('commun.temps.il_y_a_heures', { n: heures })
  const jours = Math.floor(heures / 24)
  if (jours < 7) return t('commun.temps.il_y_a_jours', { n: jours })
  return formaterDate(iso)
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <AfricansBandeauModule
        :titre="t('social.notifications.titre')"
        :sous-titre="t('social.notifications.sous_titre')"
        image="/images/africans/heros/hero-accueil.jpg"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: t('social.notifications.titre') }]">
        <template #action>
          <AfricansBouton
            v-if="nbNonLues > 0"
            variante="secondaire"
            icone="fa-solid fa-check"
            @click="toutLire"
          >
            {{ t('social.notifications.tout_marquer_lu') }}
          </AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-5">
      <div v-if="chargement && !notifications.length" class="flex flex-col gap-3">
        <div v-for="n in 5" :key="n" class="h-20 animate-pulse rounded-[10px] bg-af-bordure" />
      </div>

      <div v-else-if="!notifications.length" class="rounded-[10px] border border-af-bordure bg-white p-12 text-center">
        <font-awesome-icon icon="fa-solid fa-bell" class="text-4xl text-af-atone-2" />
        <p class="mt-4 text-[16px]/[1.4] font-bold">
          {{ typeFiltre ? t('social.notifications.aucune_de_ce_type') : t('social.notifications.aucune') }}
        </p>
        <p class="mt-2 text-[14px]/[1.4] text-af-corps">
          {{ t('social.notifications.aucune_explication') }}
        </p>
      </div>

      <template v-else>
        <button
          v-for="n in notifications"
          :key="n.id"
          type="button"
          class="flex w-full items-start gap-4 rounded-[10px] border bg-white p-4 text-start transition hover:border-af-chocolat"
          :class="n.lu ? 'border-af-bordure' : 'border-af-chocolat/30 bg-af-chocolat/5'"
          @click="ouvrir(n)"
        >
          <span class="grid size-10 shrink-0 place-items-center rounded-full bg-af-fond text-af-chocolat">
            <font-awesome-icon :icon="['fas', iconeNotification(n.type_)]" />
          </span>

          <span class="flex min-w-0 flex-1 flex-col gap-1">
            <span class="text-[14px]/[1.4] text-af-encre" :class="!n.lu && 'font-bold'">
              {{ n.message_cle ? t(n.message_cle) : n.message }}
            </span>
            <span class="flex flex-wrap items-center gap-x-3 text-[12px]/[1.4] text-af-atone">
              <span>{{ t(cleTypeNotification(n.type_)) }}</span>
              <span>·</span>
              <span>{{ dateRelative(n.created_at) }}</span>
            </span>
          </span>

          <!-- Pastille de non-lu : le fond teinté suffit à l'œil, pas au
               daltonien ni au lecteur d'écran. -->
          <span v-if="!n.lu" class="mt-1 size-2.5 shrink-0 rounded-full bg-af-chocolat">
            <span class="sr-only">{{ t('social.notifications.non_lue') }}</span>
          </span>
        </button>

        <div v-if="!finDeListe" class="flex justify-center pt-2">
          <AfricansBouton
            variante="secondaire"
            :desactive="chargement"
            :tourne="chargement"
            :icone="chargement ? 'fa-solid fa-spinner' : 'fa-solid fa-arrow-down'"
            @click="chargerPlus"
          >
            {{ chargement ? t('commun.etats.chargement') : t('commun.actions.charger_plus') }}
          </AfricansBouton>
        </div>
      </template>
    </div>

    <template #rail>
      <AfricansPanneau :titre="t('commun.actions.filtrer')" icone="fa-solid fa-sliders" :action-libelle="t('commun.general.tous')" @action="typeFiltre = ''">
        <div class="flex flex-col">
          <button
            v-for="cle in typesFiltre"
            :key="cle"
            type="button"
            class="flex items-center gap-3 rounded-[10px] px-3 py-2 text-start text-[14px]/[1.4] transition hover:bg-af-fond"
            :class="typeFiltre === cle ? 'font-bold text-af-chocolat' : 'text-af-corps'"
            @click="typeFiltre = cle"
          >
            <font-awesome-icon :icon="['fas', iconeNotification(cle)]" class="w-4 shrink-0" />
            {{ t(cleTypeNotification(cle)) }}
          </button>
        </div>
      </AfricansPanneau>

      <AfricansPanneau :titre="t('social.notifications.non_lues')" icone="fa-solid fa-bell">
        <p class="text-[14px]/[1.4] text-af-corps">
          <span class="text-[20px]/[1.4] font-bold text-af-chocolat">{{ nbNonLues }}</span>
          {{ t('social.notifications.en_attente_lecture', nbNonLues) }}
        </p>
      </AfricansPanneau>
    </template>
  </NuxtLayout>
</template>
