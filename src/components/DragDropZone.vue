<script setup lang="ts">
import { ref } from 'vue'
import { UploadCloud } from 'lucide-vue-next'
import { useDropZone } from '@vueuse/core'
import { open } from '@tauri-apps/plugin-dialog'

const dropZoneRef = ref<HTMLElement | null>(null)
const isOverDropZone = ref(false)

const { } = useDropZone(dropZoneRef, {
  onDrop: (files) => {
    isOverDropZone.value = false
    emit('files-dropped', files)
  },
  onEnter: () => {
    isOverDropZone.value = true
  },
  onLeave: () => {
    isOverDropZone.value = false
  },
})

const emit = defineEmits<{
  (e: 'files-dropped', files: File[] | null): void
}>()

async function onFileSelect() {
  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: 'Seleccionar carpeta de imágenes'
    })

    if (selected) {
      // selected is a string (path) or string[] (if multiple: true)
      const paths = Array.isArray(selected) ? selected : [selected]
      emit('files-dropped', paths as any) // Logic in App.vue handles paths
    }
  } catch (error) {
    console.error('Error selecting folder:', error)
  }
}
</script>

<template>
  <div ref="dropZoneRef"
    class="relative group cursor-pointer overflow-hidden rounded-3xl border-2 border-dashed transition-all duration-500 ease-out"
    :class="[
      isOverDropZone
        ? 'border-purple-500 bg-purple-500/10 scale-[1.02] shadow-[0_0_50px_-12px_rgba(168,85,247,0.5)]'
        : 'border-neutral-700 hover:border-neutral-500 hover:bg-neutral-900/50 bg-neutral-900/30'
    ]" @click="onFileSelect">
    <div
      class="absolute inset-0 bg-gradient-to-br from-purple-500/5 to-blue-500/5 opacity-0 group-hover:opacity-100 transition-opacity duration-500">
    </div>

    <div class="flex flex-col items-center justify-center py-12 px-4 text-center relative z-10">
      <div
        class="mb-2 p-6 rounded-2xl bg-gradient-to-br from-neutral-800 to-neutral-900 shadow-2xl ring-1 ring-white/10 transition-transform duration-500 group-hover:scale-110 group-hover:rotate-3">
        <UploadCloud class="w-6 h-6 text-purple-400 transition-colors duration-300 group-hover:text-purple-300"
          :class="{ 'animate-bounce': isOverDropZone }" />
      </div>

      <h3 class="text-2xl font-bold bg-clip-text text-transparent bg-gradient-to-r from-white to-neutral-400 mb-2">
        Arrastra tu carpeta aquí
      </h3>
      <p class="text-neutral-400 text-sm max-w-xs mx-auto group-hover:text-neutral-300 transition-colors">
        O haz click para seleccionar. Convertiremos tus imágenes a AVIF automáticamente.
      </p>
    </div>
  </div>
</template>
