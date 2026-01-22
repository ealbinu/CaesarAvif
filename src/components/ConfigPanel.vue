<script setup lang="ts">
import { computed } from 'vue'
import { Settings, Sliders, Trash2, Maximize, Sparkles, Link, FileCode } from 'lucide-vue-next'

const props = defineProps<{
  modelValue: {
    deleteOriginals: boolean
    outputFormats: string[]
    quality: number
    resize: {
      enabled: boolean
      width: number | null
      height: number | null
      fit: 'cover' | 'contain' | 'fill' | 'inside' | 'outside'
    }
    seoEnabled: boolean
    openaiApiKey: string
    updateReferences: boolean
    seoTagsEnabled: boolean
  }
}>()

const emit = defineEmits<{
  (e: 'update:modelValue', value: any): void
}>()

const config = computed({
  get: () => props.modelValue,
  set: (val) => emit('update:modelValue', val)
})

const qualityLabel = computed(() => {
  if (config.value.quality > 80) return 'Alta (Archivo más grande)'
  if (config.value.quality > 50) return 'Balanceada'
  return 'Baja (Máxima compresión)'
})

function toggleFormat(format: string) {
  const index = config.value.outputFormats.indexOf(format)
  if (index === -1) {
    config.value.outputFormats.push(format)
  } else {
    config.value.outputFormats.splice(index, 1)
  }
}
</script>

<template>
  <div class="bg-neutral-900/50 backdrop-blur-md rounded-3xl border border-white/5 p-6 space-y-8">
    <div class="flex items-center gap-3 text-white/80 mb-2">
      <Settings class="w-5 h-5 text-purple-400" />
      <h2 class="font-semibold tracking-wide">Configuración</h2>
    </div>

    <!-- Output Formats -->
    <div class="space-y-3">
      <label class="text-xs font-medium text-neutral-500 uppercase tracking-wider">Formatos de entrada</label>
      <div class="flex flex-wrap gap-2">
        <div v-for="format in ['jpg', 'png', 'webp', 'jpeg']" :key="format" class="relative group cursor-pointer"
          @click="toggleFormat(format)">
          <div class="px-3 py-1.5 rounded-lg border text-sm transition-all duration-300" :class="config.outputFormats.includes(format)
            ? 'bg-purple-600 border-purple-500 text-white shadow-lg shadow-purple-500/20'
            : 'bg-neutral-800 border-neutral-700 text-neutral-400 hover:bg-neutral-700'">
            {{ format }}
          </div>
        </div>
        <span class="text-xs text-neutral-600 self-center ml-2">Convertir a .AVIF</span>
      </div>
    </div>

    <!-- Quality Slider -->
    <div class="space-y-4">
      <div class="flex justify-between items-end">
        <label class="text-xs font-medium text-neutral-500 uppercase tracking-wider flex items-center gap-2">
          <Sliders class="w-3 h-3" /> Calidad
        </label>
        <span class="text-xs text-purple-400 font-mono">{{ config.quality }}% - {{ qualityLabel }}</span>
      </div>
      <input v-model.number="config.quality" type="range" min="1" max="100"
        class="w-full h-2 bg-neutral-800 rounded-lg appearance-none cursor-pointer accent-purple-500 hover:accent-purple-400 transition-all">
    </div>

    <!-- Resize Options -->
    <div class="space-y-3">
      <div class="flex items-center justify-between">
        <label class="text-xs font-medium text-neutral-500 uppercase tracking-wider flex items-center gap-2">
          <Maximize class="w-3 h-3" /> Redimensionar
        </label>
        <button @click="config.resize.enabled = !config.resize.enabled"
          class="w-10 h-5 rounded-full relative transition-colors duration-300 focus:outline-none"
          :class="config.resize.enabled ? 'bg-purple-500' : 'bg-neutral-700'">
          <span class="absolute top-1 left-1 bg-white w-3 h-3 rounded-full transition-transform duration-300"
            :class="config.resize.enabled ? 'translate-x-5' : 'translate-x-0'"></span>
        </button>
      </div>

      <div v-if="config.resize.enabled"
        class="grid grid-cols-2 gap-4 mt-2 animate-in slide-in-from-top-2 fade-in duration-300">
        <div class="space-y-1">
          <label class="text-[10px] text-neutral-500">Max Ancho (px)</label>
          <input v-model.number="config.resize.width" type="number" placeholder="Ej: 1920"
            class="w-full bg-neutral-800 border border-neutral-700 rounded-lg px-3 py-2 text-sm text-white focus:border-purple-500 focus:ring-1 focus:ring-purple-500 outline-none transition-colors">
        </div>
        <div class="space-y-1">
          <label class="text-[10px] text-neutral-500">Max Alto (px)</label>
          <input v-model.number="config.resize.height" type="number" placeholder="Ej: 1080"
            class="w-full bg-neutral-800 border border-neutral-700 rounded-lg px-3 py-2 text-sm text-white focus:border-purple-500 focus:ring-1 focus:ring-purple-500 outline-none transition-colors">
        </div>
      </div>
    </div>

    <!-- IA & SEO -->
    <div class="space-y-4 pt-4 border-t border-white/5">
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-3">
          <div class="p-2 rounded-lg bg-neutral-800 text-purple-400">
            <Sparkles class="w-4 h-4" />
          </div>
          <div class="flex flex-col">
            <span class="text-sm font-medium text-neutral-300">SEO & IA</span>
            <span class="text-xs text-neutral-600">Renombrado inteligente</span>
          </div>
        </div>
        <button @click="config.seoEnabled = !config.seoEnabled"
          class="w-10 h-5 rounded-full relative transition-colors duration-300 focus:outline-none"
          :class="config.seoEnabled ? 'bg-purple-500' : 'bg-neutral-700'">
          <span class="absolute top-1 left-1 bg-white w-3 h-3 rounded-full transition-transform duration-300"
            :class="config.seoEnabled ? 'translate-x-5' : 'translate-x-0'"></span>
        </button>
      </div>

      <div v-if="config.seoEnabled" class="space-y-4 animate-in slide-in-from-top-2 fade-in duration-300">
        <div class="space-y-2">
          <label class="text-[10px] text-neutral-500 uppercase tracking-widest pl-1">OpenAI API Key</label>
          <div class="relative">
            <input v-model="config.openaiApiKey" type="password" placeholder="sk-..."
              class="w-full bg-neutral-800 border border-neutral-700 rounded-xl px-4 py-2.5 text-sm text-white focus:border-purple-500 focus:ring-1 focus:ring-purple-500 outline-none transition-all placeholder:text-neutral-600">
          </div>
        </div>

        <div
          class="flex items-center justify-between p-3 rounded-xl bg-neutral-800/50 border border-white/5 group cursor-pointer"
          @click="config.updateReferences = !config.updateReferences">
          <div class="flex items-center gap-3">
            <Link class="w-4 h-4 text-neutral-400" />
            <div class="flex flex-col">
              <span class="text-xs font-medium text-neutral-300">Actualizar referencias</span>
              <span class="text-[10px] text-neutral-500">En HTML, CSS, JS, etc.</span>
            </div>
          </div>
          <div class="w-4 h-4 rounded border flex items-center justify-center transition-colors"
            :class="config.updateReferences ? 'bg-purple-500 border-purple-500' : 'border-neutral-600 bg-transparent'">
            <svg v-if="config.updateReferences" class="w-2.5 h-2.5 text-white" viewBox="0 0 24 24" fill="none"
              stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round">
              <polyline points="20 6 9 17 4 12"></polyline>
            </svg>
          </div>
        </div>

        <div
          class="flex items-center justify-between p-3 rounded-xl bg-neutral-800/50 border border-white/5 group cursor-pointer"
          @click="config.seoTagsEnabled = !config.seoTagsEnabled">
          <div class="flex items-center gap-3">
            <FileCode class="w-4 h-4 text-neutral-400" />
            <div class="flex flex-col">
              <span class="text-xs font-medium text-neutral-300">Optimizar etiquetas SEO</span>
              <span class="text-[10px] text-neutral-500">Añade Picture, Alt, Title, etc.</span>
            </div>
          </div>
          <div class="w-4 h-4 rounded border flex items-center justify-center transition-colors"
            :class="config.seoTagsEnabled ? 'bg-purple-500 border-purple-500' : 'border-neutral-600 bg-transparent'">
            <svg v-if="config.seoTagsEnabled" class="w-2.5 h-2.5 text-white" viewBox="0 0 24 24" fill="none"
              stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round">
              <polyline points="20 6 9 17 4 12"></polyline>
            </svg>
          </div>
        </div>

        <p class="text-[10px] text-neutral-500 leading-relaxed px-1">
          Se requiere una API Key de OpenAI para analizar las imágenes. Los nombres se generarán automáticamente para
          optimizar el SEO, se actualizarán las referencias y se generarán etiquetas HTML avanzadas.
        </p>
      </div>
    </div>

    <!-- Delete Originals -->
    <div class="pt-4 border-t border-white/5">
      <div class="flex items-center justify-between group cursor-pointer"
        @click="config.deleteOriginals = !config.deleteOriginals">
        <div class="flex items-center gap-3">
          <div
            class="p-2 rounded-lg bg-neutral-800 text-neutral-400 group-hover:text-red-400 group-hover:bg-red-500/10 transition-colors">
            <Trash2 class="w-4 h-4" />
          </div>
          <div class="flex flex-col">
            <span class="text-sm font-medium text-neutral-300 group-hover:text-white transition-colors">Eliminar
              originales</span>
            <span class="text-xs text-neutral-600">Reemplazar archivos tras convertir</span>
          </div>
        </div>

        <div class="w-5 h-5 rounded border flex items-center justify-center transition-colors"
          :class="config.deleteOriginals ? 'bg-red-500 border-red-500' : 'border-neutral-600 bg-transparent'">
          <svg v-if="config.deleteOriginals" class="w-3 h-3 text-white" viewBox="0 0 24 24" fill="none"
            stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
            <polyline points="20 6 9 17 4 12"></polyline>
          </svg>
        </div>
      </div>
    </div>
  </div>
</template>
