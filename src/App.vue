<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import DragDropZone from './components/DragDropZone.vue'
import ConfigPanel from './components/ConfigPanel.vue'
import TerminalLog from './components/TerminalLog.vue'

interface LogEntry {
  id: string
  message: string
  type: 'info' | 'success' | 'error' | 'processing'
  timestamp: string
}

const logs = ref<LogEntry[]>([])

const config = ref({
  deleteOriginals: false,
  outputFormats: ['jpg', 'png', 'webp', 'jpeg'], // Current implementation accepts any of these, but we could filter.
  quality: 80,
  resize: {
    enabled: false,
    width: null as number | null,
    height: null as number | null,
    fit: 'cover' as const
  },
  seoEnabled: false,
  openaiApiKey: '',
  updateReferences: false,
  seoTagsEnabled: false
})

const isProcessing = ref(false)

function addLog(message: string, type: LogEntry['type'] = 'info') {
  const now = new Date()
  const timeString = `${now.getHours().toString().padStart(2, '0')}:${now.getMinutes().toString().padStart(2, '0')}:${now.getSeconds().toString().padStart(2, '0')}`

  logs.value.push({
    id: crypto.randomUUID(),
    message,
    type,
    timestamp: timeString
  })
}

async function handleFilesDropped(files: (File | string)[] | null) {
  if (!files || files.length === 0) return

  // In Tauri, drag-and-drop might give File objects (with .path) 
  // and our dialog returns string paths.
  const filePaths = files.map(f => {
    if (typeof f === 'string') return f
    return (f as any).path
  }).filter(Boolean)

  if (filePaths.length === 0) {
    addLog('No se pudieron obtener las rutas de los archivos.', 'error')
    return
  }

  isProcessing.value = true
  if (logs.value.length > 0) {
    addLog('----------------------------------------', 'info')
  }
  addLog(`Recibidos ${filePaths.length} elementos. Iniciando análisis...`, 'info')

  try {
    // Send to main process
    await invoke('start_processing', {
      paths: filePaths,
      config: JSON.parse(JSON.stringify(config.value)) // simple clone
    })
  } catch (error: any) {
    addLog(`Error al iniciar el proceso: ${error.message}`, 'error')
    isProcessing.value = false
  }
}

// Listen to IPC events
let unlistenLog: (() => void) | undefined
let unlistenComplete: (() => void) | undefined
let unlistenDragDrop: (() => void) | undefined

onMounted(async () => {
  // Native Tauri drag-drop handling
  const webview = getCurrentWebview()
  unlistenDragDrop = await webview.onDragDropEvent((event) => {
    if (event.payload.type === 'drop') {
      handleFilesDropped(event.payload.paths)
    }
  })

  unlistenLog = await listen('log-update', (event: any) => {
    const data = event.payload as { message: string, type: LogEntry['type'] }
    addLog(data.message, data.type)
  })

  unlistenComplete = await listen('process-complete', (_event: any) => {
    isProcessing.value = false
    addLog('✨ Todo el procesamiento ha finalizado con éxito.', 'success')
  })
})

onUnmounted(() => {
  if (unlistenLog) unlistenLog()
  if (unlistenComplete) unlistenComplete()
  if (unlistenDragDrop) unlistenDragDrop()
})

</script>

<template>
  <div
    class="h-screen w-screen bg-neutral-950 text-white flex flex-col relative overflow-hidden selection:bg-purple-500/30">

    <!-- Window Drag Region (Title Bar) -->
    <div class="absolute top-0 left-0 right-0 h-10 w-full z-50 flex items-center justify-center" data-tauri-drag-region>
      <!-- We can put the title here if we want, or just leave it as a handle -->
    </div>

    <!-- Background Decor -->
    <div class="fixed top-0 left-0 w-full h-full overflow-hidden pointer-events-none z-0">
      <div
        class="absolute top-[-10%] left-[-10%] w-[40%] h-[40%] bg-purple-600/20 rounded-full blur-[120px] animate-pulse-slow">
      </div>
      <div
        class="absolute bottom-[-10%] right-[-10%] w-[40%] h-[40%] bg-blue-600/10 rounded-full blur-[120px] animate-pulse-slow"
        style="animation-delay: 2s"></div>
    </div>

    <!-- Main Content Container -->
    <div class="flex-1 w-full h-full p-6 pt-12 z-10 flex items-center justify-center">
      <div class="w-full max-w-6xl h-[85vh] grid grid-cols-1 lg:grid-cols-12 gap-6">

        <!-- Left Column: Controls & Input -->
        <!-- Added max-h-full to ensure scrolling works within the grid cell -->
        <div
          class="lg:col-span-8 flex flex-col gap-6 h-full max-h-full overflow-y-auto pr-2 scrollbar-thin scrollbar-thumb-neutral-800 pb-4">
          <!-- Header (Non-draggable visually, but we have top bar) -->
          <div class="flex items-center gap-3 px-2 py-2 select-none">
            <img src="./assets/logo.png" class="w-10 h-10 rounded-xl shadow-lg shadow-purple-500/20 object-cover" />
            <div>
              <h1 class="text-2xl font-bold tracking-tight">CaesarAvif</h1>
              <p class="text-xs text-neutral-500 uppercase tracking-widest">Image Converter</p>
            </div>
          </div>

          <!-- Drop Zone -->
          <div class="flex-none min-h-[200px]">
            <DragDropZone @files-dropped="handleFilesDropped" class="h-64" />
          </div>

          <!-- Config -->
          <div class="flex-none">
            <ConfigPanel v-model="config" />
          </div>
        </div>

        <!-- Right Column: Terminal / Status -->
        <div class="lg:col-span-4 h-full max-h-full relative perspective-1000 hidden lg:block overflow-hidden">
          <TerminalLog :logs="logs" class="h-full shadow-2xl" />
        </div>
      </div>
    </div>
  </div>
</template>

<style>
.animate-pulse-slow {
  animation: pulse 8s cubic-bezier(0.4, 0, 0.6, 1) infinite;
}

@keyframes pulse {

  0%,
  100% {
    opacity: 0.5;
    transform: scale(1);
  }

  50% {
    opacity: 0.8;
    transform: scale(1.1);
  }
}
</style>
