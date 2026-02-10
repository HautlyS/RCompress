<template>
  <div class="space-y-6">
    <!-- File Selection Card -->
    <div v-if="error" class="bg-red-900/30 border border-red-800 rounded-xl p-4 text-red-300">
      ❌ {{ error }}
    </div>

    <div
      class="relative bg-gradient-to-br from-slate-800/50 to-slate-900/50 backdrop-blur border border-slate-700 rounded-xl p-8 hover:border-slate-600 transition cursor-pointer overflow-hidden"
      :class="{ 'bg-slate-700/50 border-blue-500 ring-2 ring-blue-500/50': isDragging }"
      @click="selectFiles"
      @dragover.prevent="isDragging = true"
      @dragleave="isDragging = false"
      @drop.prevent="handleDrop"
    >
      <div class="absolute inset-0 opacity-5 pointer-events-none">
        <div class="absolute inset-0 bg-gradient-to-r from-blue-500 to-transparent"></div>
      </div>

      <div class="relative text-center">
        <div class="text-6xl mb-4">{{ selectedFolder ? '📁' : '📂' }}</div>
        <h3 class="text-2xl font-bold mb-2">
          {{ selectedFolder ? selectedFolder.split('/').pop() : 'Select Folder or Drag Files' }}
        </h3>
        <p class="text-sm text-slate-400 mb-6">
          {{
            compressionStore.files.length > 0
              ? `${compressionStore.files.length} files found • ${formatSize(compressionStore.totalSize)}`
              : 'Click to browse or drag files here'
          }}
        </p>
        <div class="flex gap-3 justify-center">
          <button
            class="px-6 py-3 bg-blue-600 hover:bg-blue-700 rounded-lg font-medium transition"
            @click="compressionStore.selectFolder"
          >
            📂 Browse Folder
          </button>
          <button
            v-if="compressionStore.files.length > 0"
            class="px-6 py-3 bg-slate-700 hover:bg-slate-600 rounded-lg font-medium transition"
            @click="compressionStore.resetAll"
          >
            Clear
          </button>
        </div>
      </div>
    </div>

    <!-- Files List -->
    <div v-if="compressionStore.files.length > 0" class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
      <div class="flex items-center justify-between mb-6">
        <h3 class="text-xl font-bold">Files to Compress</h3>
        <div class="text-sm text-slate-400">
          <span class="font-bold text-white">{{ compressionStore.files.length }}</span> files •
          <span class="font-bold text-white">{{ formatSize(compressionStore.totalSize) }}</span>
        </div>
      </div>

      <div class="grid gap-2 max-h-72 overflow-y-auto pr-2">
        <div
          v-for="file in compressionStore.files"
          :key="file.path"
          class="flex items-center gap-4 bg-slate-700/50 p-4 rounded-lg hover:bg-slate-700 transition"
        >
          <div class="text-3xl flex-shrink-0">
            {{ isFileImage(file) ? '🖼️' : '🎬' }}
          </div>
          <div class="flex-1 min-w-0">
            <p class="font-medium truncate">{{ file.filename }}</p>
            <div class="text-xs text-slate-400 space-x-2">
              <span>{{ formatSize(file.size_bytes) }}</span>
              <span v-if="file.dimensions">• {{ file.dimensions[0] }}×{{ file.dimensions[1] }}</span>
              <span v-if="file.duration_seconds">• {{ formatDuration(file.duration_seconds) }}</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Settings Grid -->
    <div class="grid grid-cols-1 md:grid-cols-3 gap-6">
      <!-- Quality Slider -->
      <div class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
        <label class="block text-sm font-semibold mb-4 text-slate-300">
          Quality: <span class="text-blue-400 text-lg">{{ compressionStore.settings.quality }}%</span>
        </label>
        <input
          v-model.number="qualityInput"
          type="range"
          min="1"
          max="100"
          class="w-full h-2 bg-slate-700 rounded-lg appearance-none cursor-pointer accent-blue-500"
          @change="updateQuality"
        />
        <div class="flex justify-between text-xs text-slate-400 mt-3">
          <span>📉 Low</span>
          <span>⚖️ Balanced</span>
          <span>🎨 High</span>
        </div>
      </div>

      <!-- Format Selection -->
      <div class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
        <label class="block text-sm font-semibold mb-4 text-slate-300">Output Format</label>
        <div class="grid grid-cols-2 gap-2">
          <button
            v-for="format in (['webp', 'avif', 'jpeg', 'png'] as const)"
            :key="format"
            :class="[
              'py-2 px-3 rounded-lg font-medium transition text-sm uppercase',
              compressionStore.settings.target_format === format
                ? 'bg-blue-600 text-white'
                : 'bg-slate-700 text-slate-300 hover:bg-slate-600',
            ]"
            @click="compressionStore.updateSettings({ target_format: format })"
          >
            {{ format }}
          </button>
        </div>
      </div>

      <!-- Options -->
      <div class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
        <label class="block text-sm font-semibold mb-4 text-slate-300">Options</label>
        <div class="space-y-3">
          <label class="flex items-center gap-3 cursor-pointer">
            <input
              type="checkbox"
              :checked="compressionStore.settings.use_parallel"
              class="w-4 h-4 rounded accent-blue-500"
              @change="compressionStore.updateSettings({ use_parallel: !compressionStore.settings.use_parallel })"
            />
            <span class="text-sm">Parallel</span>
          </label>
          <label class="flex items-center gap-3 cursor-pointer">
            <input
              type="checkbox"
              :checked="compressionStore.settings.strip_metadata"
              class="w-4 h-4 rounded accent-blue-500"
              @change="compressionStore.updateSettings({ strip_metadata: !compressionStore.settings.strip_metadata })"
            />
            <span class="text-sm">Strip Metadata</span>
          </label>
        </div>
      </div>
    </div>

    <!-- Progress Bar -->
    <div v-if="compressionStore.isCompressing" class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
      <div class="flex items-center justify-between mb-3">
        <span class="font-medium">Compressing...</span>
        <span class="text-sm text-slate-400">{{ compressionStore.progress }}%</span>
      </div>
      <div class="w-full h-3 bg-slate-700 rounded-full overflow-hidden">
        <div
          class="h-full bg-gradient-to-r from-blue-500 to-blue-600 transition-all duration-300"
          :style="{ width: compressionStore.progress + '%' }"
        ></div>
      </div>
      <p class="text-xs text-slate-400 mt-3">{{ compressionStore.currentFile }}</p>
    </div>

    <!-- Action Buttons -->
    <div v-if="compressionStore.files.length > 0" class="flex gap-4">
      <button
        :disabled="compressionStore.isCompressing"
        class="flex-1 bg-gradient-to-r from-green-600 to-emerald-600 hover:from-green-700 hover:to-emerald-700 disabled:from-slate-600 disabled:to-slate-600 disabled:cursor-not-allowed text-white font-bold py-4 px-6 rounded-lg transition flex items-center justify-center gap-3"
        @click="startCompression"
      >
        <span v-if="!compressionStore.isCompressing">🚀 Start Compression</span>
        <span v-else>⏳ Compressing...</span>
      </button>
      <button
        v-if="compressionStore.isCompressing"
        class="px-6 py-4 bg-red-600 hover:bg-red-700 text-white font-bold rounded-lg transition"
        @click="compressionStore.cancelCompression"
      >
        Stop
      </button>
    </div>

    <!-- Results -->
    <div v-if="compressionStore.results.length > 0" class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
      <div class="flex items-center justify-between mb-6">
        <h3 class="text-xl font-bold">Results</h3>
        <button
          class="text-sm px-3 py-1 bg-slate-700 hover:bg-slate-600 rounded transition"
          @click="compressionStore.clearResults"
        >
          Clear
        </button>
      </div>

      <div class="grid gap-3 max-h-96 overflow-y-auto">
        <div
          v-for="(result, idx) in compressionStore.results"
          :key="idx"
          :class="[
            'p-4 rounded-lg border',
            result.success
              ? 'bg-emerald-900/30 border-emerald-800 text-emerald-100'
              : 'bg-red-900/30 border-red-800 text-red-100',
          ]"
        >
          <div class="flex items-center justify-between">
            <div>
              <p class="font-medium">{{ result.filename }}</p>
              <p class="text-xs opacity-75">
                {{ formatSize(result.original_size) }} →
                {{ formatSize(result.compressed_size) }}
                ({{ result.compression_ratio }}%)
              </p>
            </div>
            <span class="text-xl">{{ result.success ? '✅' : '❌' }}</span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { useCompressionStore } from '../stores/compression'
import type { TargetFormat } from '../types'

const compressionStore = useCompressionStore()
const isDragging = ref(false)
const qualityInput = ref(compressionStore.settings.quality)
const error = ref<string | null>(null)

const selectedFolder = computed(() => compressionStore.selectedFolder)

function formatSize(bytes: number): string {
  if (bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return (bytes / Math.pow(k, i)).toFixed(2) + ' ' + sizes[i]
}

function formatDuration(seconds: number): string {
  const mins = Math.floor(seconds / 60)
  const secs = Math.floor(seconds % 60)
  return `${mins}:${secs.toString().padStart(2, '0')}`
}

function updateQuality(event: Event): void {
  const value = (event.target as HTMLInputElement).valueAsNumber
  qualityInput.value = value
  compressionStore.updateSettings({ quality: value })
}

async function selectFiles(): Promise<void> {
  error.value = null
  try {
    await compressionStore.selectFolder()
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e)
  }
}

function handleDrop(event: DragEvent): void {
  isDragging.value = false
  if (event.dataTransfer?.files) {
    console.log('Files dropped:', event.dataTransfer.files)
  }
}

async function startCompression(): Promise<void> {
  error.value = null
  try {
    await compressionStore.startCompression()
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e)
  }
}

function isFileImage(file: any): boolean {
  return 'image' in file.file_type
}
</script>
