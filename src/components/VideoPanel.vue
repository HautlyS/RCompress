<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="bg-gradient-to-r from-slate-800/50 to-slate-900/50 backdrop-blur border border-slate-700 rounded-xl p-8">
      <div class="flex items-center gap-4">
        <div class="text-5xl">🎬</div>
        <div>
          <h2 class="text-3xl font-bold">Video Compression</h2>
          <p class="text-slate-400">Optimize video files with advanced codecs</p>
        </div>
      </div>
    </div>

    <!-- File Selection -->
    <div
      class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-8 cursor-pointer hover:border-slate-600 transition"
      :class="{ 'border-blue-500 bg-slate-700/50': isDragging }"
      @click="selectVideoFile"
      @dragover.prevent="isDragging = true"
      @dragleave="isDragging = false"
      @drop.prevent="handleDrop"
    >
      <div class="text-center">
        <div class="text-4xl mb-3">📽️</div>
        <h3 class="text-xl font-semibold mb-2">Select Video File</h3>
        <p class="text-slate-400 mb-4">
          {{ selectedVideo ? selectedVideo.filename : 'Click or drag video file here' }}
        </p>
        <button class="px-6 py-2 bg-blue-600 hover:bg-blue-700 rounded-lg font-medium transition">
          Browse Files
        </button>
      </div>
    </div>

    <!-- Video Info Card -->
    <div v-if="selectedVideo" class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
      <h3 class="font-bold mb-4">Video Information</h3>
      <div class="grid grid-cols-2 md:grid-cols-4 gap-4">
        <div>
          <p class="text-sm text-slate-400">Filename</p>
          <p class="font-mono text-sm">{{ selectedVideo.filename }}</p>
        </div>
        <div>
          <p class="text-sm text-slate-400">Size</p>
          <p class="font-mono text-sm">{{ formatSize(selectedVideo.size_bytes) }}</p>
        </div>
        <div v-if="selectedVideo.duration_seconds">
          <p class="text-sm text-slate-400">Duration</p>
          <p class="font-mono text-sm">{{ formatDuration(selectedVideo.duration_seconds) }}</p>
        </div>
        <div v-if="selectedVideo.dimensions">
          <p class="text-sm text-slate-400">Resolution</p>
          <p class="font-mono text-sm">{{ selectedVideo.dimensions[0] }}×{{ selectedVideo.dimensions[1] }}</p>
        </div>
      </div>
    </div>

    <!-- Compression Settings -->
    <div v-if="selectedVideo" class="grid grid-cols-1 md:grid-cols-2 gap-6">
      <!-- Quality & Bitrate -->
      <div class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
        <label class="block text-sm font-semibold mb-4">
          Quality: <span class="text-blue-400">{{ quality }}%</span>
        </label>
        <input
          v-model.number="quality"
          type="range"
          min="1"
          max="100"
          class="w-full h-2 bg-slate-700 rounded-lg appearance-none cursor-pointer accent-blue-500"
        />
        <div class="text-xs text-slate-400 mt-3">
          Bitrate: ~{{ calculateBitrate(quality) }}k
        </div>
      </div>

      <!-- Format Selection -->
      <div class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
        <label class="block text-sm font-semibold mb-4">Output Format</label>
        <div class="grid grid-cols-3 gap-2">
          <button
            v-for="fmt in ['mp4', 'webm', 'av1']"
            :key="fmt"
            :class="[
              'py-2 px-3 rounded-lg font-medium transition text-sm uppercase',
              outputFormat === fmt
                ? 'bg-blue-600 text-white'
                : 'bg-slate-700 text-slate-300 hover:bg-slate-600',
            ]"
            @click="outputFormat = fmt"
          >
            {{ fmt }}
          </button>
        </div>
      </div>
    </div>

    <!-- Advanced Options -->
    <div v-if="selectedVideo" class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
      <h3 class="font-bold mb-4">Advanced Options</h3>
      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
        <label class="flex items-center gap-3">
          <input v-model="stripAudio" type="checkbox" class="w-4 h-4 rounded accent-blue-500" />
          <span class="text-sm">Remove Audio</span>
        </label>
        <label class="flex items-center gap-3">
          <input v-model="hardwareAccel" type="checkbox" class="w-4 h-4 rounded accent-blue-500" />
          <span class="text-sm">Hardware Acceleration (if available)</span>
        </label>
      </div>
    </div>

    <!-- Action Buttons -->
    <div v-if="selectedVideo" class="flex gap-4">
      <button
        :disabled="isProcessing"
        class="flex-1 bg-gradient-to-r from-green-600 to-emerald-600 hover:from-green-700 hover:to-emerald-700 disabled:from-slate-600 disabled:to-slate-600 disabled:cursor-not-allowed text-white font-bold py-4 px-6 rounded-lg transition"
        @click="compressVideo"
      >
        <span v-if="!isProcessing">🚀 Compress Video</span>
        <span v-else>⏳ Processing...</span>
      </button>
      <button
        class="px-6 py-4 bg-slate-700 hover:bg-slate-600 text-white font-bold rounded-lg transition"
        @click="clearSelection"
      >
        Clear
      </button>
    </div>

    <!-- Info Message -->
    <div class="bg-blue-900/30 border border-blue-800 rounded-xl p-4 text-sm text-blue-300">
      💡 <strong>Note:</strong> Video compression requires FFmpeg. Install it for full functionality:
      <code class="bg-slate-900 px-2 py-1 rounded text-xs block mt-2">brew install ffmpeg</code> (macOS)
      or
      <code class="bg-slate-900 px-2 py-1 rounded text-xs block mt-2">apt install ffmpeg</code> (Linux)
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'

const isDragging = ref(false)
const isProcessing = ref(false)
const selectedVideo = ref<any>(null)
const quality = ref(75)
const outputFormat = ref('mp4')
const stripAudio = ref(false)
const hardwareAccel = ref(false)

function selectVideoFile(): void {
  console.log('Select video file')
  // TODO: Implement file selection
}

function handleDrop(event: DragEvent): void {
  isDragging.value = false
  if (event.dataTransfer?.files) {
    console.log('Video dropped:', event.dataTransfer.files)
    // TODO: Handle dropped video
  }
}

function formatSize(bytes: number): string {
  if (bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return (Math.round((bytes / Math.pow(k, i)) * 100) / 100).toFixed(2) + ' ' + sizes[i]
}

function formatDuration(seconds: number): string {
  const hours = Math.floor(seconds / 3600)
  const mins = Math.floor((seconds % 3600) / 60)
  const secs = Math.floor(seconds % 60)
  return `${hours}:${mins.toString().padStart(2, '0')}:${secs.toString().padStart(2, '0')}`
}

function calculateBitrate(q: number): number {
  return Math.max(500, Math.floor((q / 100) * 8000))
}

async function compressVideo(): Promise<void> {
  if (!selectedVideo.value) return
  isProcessing.value = true
  try {
    // TODO: Implement video compression
    console.log('Compressing video...')
  } finally {
    isProcessing.value = false
  }
}

function clearSelection(): void {
  selectedVideo.value = null
  quality.value = 75
  outputFormat.value = 'mp4'
  stripAudio.value = false
  hardwareAccel.value = false
}
</script>
