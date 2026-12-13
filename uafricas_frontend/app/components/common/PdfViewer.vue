<template>
  <Transition name="fade">
    <div v-if="url" class="fixed inset-0 z-50 flex items-center justify-center">
      <!-- Overlay -->
      <div
        class="absolute inset-0 bg-black/70"
        @click="$emit('close')"
      ></div>

      <!-- Modal content - Full height -->
      <div class="relative w-full h-full max-w-5xl mx-auto my-8 animate-zoomIn">
        <div class="bg-af-surface rounded-lg overflow-hidden shadow-md h-full flex flex-col">
          <!-- Header -->
          <div class="py-3 px-4 flex items-center justify-between bg-custom-chocolat">
            <h2 class="text-white font-bold">{{ $t('coquille.pdf.titre') }}</h2>
            <div class="flex space-x-2">
              <button
                v-if="acces === 'Téléchargeable'"
                @click="downloadPDF"
                class="px-3 py-1 bg-af-vert text-white rounded-lg hover:bg-af-vert transition-colors flex items-center"
              >
                <svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4 me-1" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4" />
                </svg>
                {{ $t('commun.actions.telecharger') }}
              </button>
              <button
                @click="$emit('close')"
                class="p-1 hover:bg-af-faux/20 rounded-full transition-colors"
              >
                <svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
                </svg>
              </button>
            </div>
          </div>

          <!-- PDF viewer body -->
          <div class="flex-1 bg-af-fond overflow-hidden">
            <iframe
              :src="`${url}#toolbar=0`"
              class="w-full h-full"
              frameborder="0"
            ></iframe>
          </div>

          <!-- Page navigation footer -->
          <div class="bg-af-fond border-t border-af-bordure px-4 py-3 flex justify-between items-center">
            <button
              class="px-4 py-2 bg-af-bordure text-af-corps rounded-lg hover:bg-af-bordure transition-colors flex items-center"
              @click="previousPage"
            >
              <svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4 me-1" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7" />
              </svg>
              {{ $t('coquille.pdf.page_precedente') }}
            </button>
            <div class="text-af-corps">
              {{ $t('coquille.pdf.page') }} <span class="font-bold">{{ currentPage }}</span> / <span>{{ totalPages }}</span>
            </div>
            <button
              class="px-4 py-2 bg-af-bordure text-af-corps rounded-lg hover:bg-af-bordure transition-colors flex items-center"
              @click="nextPage"
            >
              {{ $t('coquille.pdf.page_suivante') }}
              <svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4 ms-1" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7" />
              </svg>
            </button>
          </div>
        </div>
      </div>
    </div>
  </Transition>
</template>

<script setup lang="ts">
const props = defineProps<{
  url: string | null
  acces?: string
}>()

defineEmits<{
  close: []
}>()

// Mock page navigation state (visual only - iframe handles actual PDF navigation)
const currentPage = ref(1)
const totalPages = ref(10)

function previousPage() {
  if (currentPage.value > 1) {
    currentPage.value--
  }
}

function nextPage() {
  if (currentPage.value < totalPages.value) {
    currentPage.value++
  }
}

function downloadPDF() {
  if (props.url) {
    const link = document.createElement('a')
    link.href = props.url
    link.setAttribute('download', 'document.pdf')
    document.body.appendChild(link)
    link.click()
    document.body.removeChild(link)
  }
}
</script>

<style scoped>
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.3s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}

@keyframes zoomIn {
  from {
    transform: scale(0.95);
    opacity: 0;
  }
  to {
    transform: scale(1);
    opacity: 1;
  }
}

.animate-zoomIn {
  animation: zoomIn 0.3s ease-out forwards;
}
</style>
