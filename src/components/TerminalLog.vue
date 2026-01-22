<script setup lang="ts">
import { ref, watch, nextTick } from 'vue'
import { Terminal, CheckCircle2, AlertCircle, Loader2 } from 'lucide-vue-next'

interface LogEntry {
  id: string
  message: string
  type: 'info' | 'success' | 'error' | 'processing'
  timestamp: string
}

const props = defineProps<{
  logs: LogEntry[]
}>()

const scrollContainer = ref<HTMLElement | null>(null)

watch(() => props.logs.length, async () => {
  await nextTick()
  if (scrollContainer.value) {
    // Force scroll to bottom container
    scrollContainer.value.scrollTop = scrollContainer.value.scrollHeight
    
    // Also try to scroll the last element into view as a backup
    const lastElement = scrollContainer.value.lastElementChild
    if (lastElement) {
       lastElement.scrollIntoView({ behavior: 'smooth', block: 'end' })
    }
  }
})
</script>

<template>
  <div class="flex flex-col h-full bg-[#0d0d0d] rounded-3xl border border-white/5 overflow-hidden shadow-inner font-mono">
    <!-- Header -->
    <div class="flex items-center justify-between px-4 py-3 bg-white/5 border-b border-white/5">
      <div class="flex items-center gap-2 text-neutral-400">
        <Terminal class="w-4 h-4" />
        <span class="text-xs font-semibold tracking-wider">TERMINAL OUTPUT</span>
      </div>
      <div class="flex gap-1.5">
        <div class="w-2.5 h-2.5 rounded-full bg-red-500/20 border border-red-500/50"></div>
        <div class="w-2.5 h-2.5 rounded-full bg-yellow-500/20 border border-yellow-500/50"></div>
        <div class="w-2.5 h-2.5 rounded-full bg-green-500/20 border border-green-500/50"></div>
      </div>
    </div>

    <!-- Logs Area -->
    <div 
      ref="scrollContainer"
      class="flex-1 overflow-y-auto p-4 space-y-2 scrollbar-thin scrollbar-thumb-neutral-800 scrollbar-track-transparent"
    >
      <div v-if="logs.length === 0" class="h-full flex flex-col items-center justify-center text-neutral-700 space-y-2">
         <Terminal class="w-8 h-8 opacity-20" />
         <p class="text-sm">Esperando tareas...</p>
      </div>

      <div 
        v-for="log in logs" 
        :key="log.id"
        class="flex flex-col gap-1 text-sm p-2 rounded transition-all animate-in fade-in slide-in-from-left-2 duration-200"
        :class="log.message.includes('Todo el procesamiento ha finalizado') 
          ? 'bg-gradient-to-r from-green-900/40 via-green-900/20 to-transparent border-l-2 border-green-500 my-2' 
          : 'hover:bg-white/5'"
      >
        <div class="flex items-center gap-2">
          <span class="text-[10px] text-neutral-600 select-none">{{ log.timestamp }}</span>
          <div class="h-[1px] flex-1 bg-white/5"></div>
        </div>

        <div class="flex items-start gap-3">
          <div class="shrink-0 pt-0.5">
            <Loader2 v-if="log.type === 'processing'" class="w-4 h-4 text-blue-400 animate-spin" />
            <CheckCircle2 v-else-if="log.type === 'success'" class="w-4 h-4 text-green-400" />
            <AlertCircle v-else-if="log.type === 'error'" class="w-4 h-4 text-red-400" />
            <div v-else class="w-4 h-4 rounded-full bg-neutral-700"></div>
          </div>

          <span 
            :class="{
              'text-neutral-300': log.type === 'info',
              'text-blue-300': log.type === 'processing',
              'text-green-300': log.type === 'success',
              'text-red-300': log.type === 'error'
            }"
            class="break-all pt-0.5"
          >
            {{ log.message }}
          </span>
        </div>
      </div>
    </div>
  </div>
</template>
