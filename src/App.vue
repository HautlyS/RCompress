<template>
  <div class="min-h-screen bg-gradient-to-br from-slate-950 via-slate-900 to-slate-950">
    <!-- Header -->
    <header class="border-b border-slate-800 sticky top-0 z-50 backdrop-blur">
      <div class="max-w-7xl mx-auto px-6 py-4 flex items-center justify-between">
        <div class="flex items-center gap-3">
          <div class="text-3xl">📦</div>
          <div>
            <h1 class="text-2xl font-bold">RCompress</h1>
            <p class="text-xs text-slate-500">v{{ version }}</p>
          </div>
        </div>
        <div class="flex items-center gap-4 text-sm text-slate-400">
          <span v-if="compressionStore.isCompressing" class="flex items-center gap-2">
            <span class="inline-block w-2 h-2 bg-green-500 rounded-full animate-pulse"></span>
            Compressing...
          </span>
        </div>
      </div>
    </header>

    <!-- Tab Navigation -->
    <nav class="border-b border-slate-800">
      <div class="max-w-7xl mx-auto px-6 flex gap-8">
        <button
          v-for="tab in tabs"
          :key="tab.id"
          :class="[
            'py-4 px-2 font-medium transition border-b-2 -mb-px',
            activeTab === tab.id
              ? 'border-blue-500 text-blue-400'
              : 'border-transparent text-slate-400 hover:text-slate-300'
          ]"
          @click="activeTab = tab.id"
        >
          <span class="mr-2">{{ tab.icon }}</span>{{ tab.label }}
        </button>
      </div>
    </nav>

    <!-- Main Content -->
    <main class="max-w-7xl mx-auto px-6 py-8">
      <Transition name="fade" mode="out-in">
        <component :is="currentComponent" :key="activeTab" />
      </Transition>
    </main>

    <!-- Footer -->
    <footer class="border-t border-slate-800 mt-16">
      <div class="max-w-7xl mx-auto px-6 py-6 text-sm text-slate-500">
        <div class="flex items-center justify-between mb-4">
          <div class="space-y-1">
            <p v-if="compressionStore.isCompressing" class="text-slate-400">
              {{ compressionStore.progress }}% • {{ compressionStore.currentFile }}
            </p>
            <p v-else class="text-slate-400">Ready</p>
            <p>
              {{ compressionStore.filesProcessed }} files processed •
              {{ formatBytes(compressionStore.totalSaved) }} saved
            </p>
          </div>
        </div>
      </div>
    </footer>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useCompressionStore } from './stores/compression'
import CompressorPanel from './components/CompressorPanel.vue'
import SettingsPanel from './components/SettingsPanel.vue'
import StatisticsPanel from './components/StatisticsPanel.vue'
import VideoPanel from './components/VideoPanel.vue'

const version = '0.4.0'
const compressionStore = useCompressionStore()

const activeTab = ref<'compress' | 'video' | 'settings' | 'stats'>('compress')

const tabs = [
  { id: 'compress', label: 'Images', icon: '🖼️' },
  { id: 'video', label: 'Videos', icon: '🎬' },
  { id: 'settings', label: 'Settings', icon: '⚙️' },
  { id: 'stats', label: 'Statistics', icon: '📊' },
] as const

const components = {
  compress: CompressorPanel,
  video: VideoPanel,
  settings: SettingsPanel,
  stats: StatisticsPanel,
} as const

const currentComponent = computed(() => {
  return components[activeTab.value as keyof typeof components]
})

function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return Math.round((bytes / Math.pow(k, i)) * 100) / 100 + ' ' + sizes[i]
}

onMounted(() => {
  compressionStore.initializeEventListeners()
})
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
</style>
