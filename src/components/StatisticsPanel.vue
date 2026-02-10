<template>
  <div class="space-y-6">
    <!-- Key Metrics -->
    <div class="grid grid-cols-1 md:grid-cols-4 gap-4">
      <div class="bg-gradient-to-br from-blue-900/30 to-blue-800/10 border border-blue-800 rounded-xl p-6">
        <p class="text-sm text-blue-300 mb-2">📊 Files Processed</p>
        <p class="text-4xl font-bold">{{ store.filesProcessed }}</p>
      </div>
      <div class="bg-gradient-to-br from-green-900/30 to-green-800/10 border border-green-800 rounded-xl p-6">
        <p class="text-sm text-green-300 mb-2">💾 Space Saved</p>
        <p class="text-3xl font-bold">{{ formatSize(store.totalSaved) }}</p>
      </div>
      <div class="bg-gradient-to-br from-purple-900/30 to-purple-800/10 border border-purple-800 rounded-xl p-6">
        <p class="text-sm text-purple-300 mb-2">📈 Success Rate</p>
        <p class="text-4xl font-bold">{{ store.successRate.toFixed(1) }}%</p>
      </div>
      <div class="bg-gradient-to-br from-orange-900/30 to-orange-800/10 border border-orange-800 rounded-xl p-6">
        <p class="text-sm text-orange-300 mb-2">📉 Avg Ratio</p>
        <p class="text-4xl font-bold">{{ store.averageCompressionRatio.toFixed(1) }}%</p>
      </div>
    </div>

    <!-- Detailed Statistics -->
    <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
      <!-- File Statistics -->
      <div class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
        <h3 class="text-xl font-bold mb-4">📁 File Statistics</h3>
        <div class="space-y-4">
          <div class="flex justify-between items-center p-3 bg-slate-700/30 rounded-lg">
            <span class="text-slate-300">Total Files</span>
            <span class="font-bold">{{ store.files.length }}</span>
          </div>
          <div class="flex justify-between items-center p-3 bg-slate-700/30 rounded-lg">
            <span class="text-slate-300">Total Size</span>
            <span class="font-bold">{{ formatSize(store.totalSize) }}</span>
          </div>
          <div class="flex justify-between items-center p-3 bg-slate-700/30 rounded-lg">
            <span class="text-slate-300">Average Size</span>
            <span class="font-bold">
              {{ store.files.length > 0 ? formatSize(store.totalSize / store.files.length) : '0 B' }}
            </span>
          </div>
        </div>
      </div>

      <!-- Compression Statistics -->
      <div class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
        <h3 class="text-xl font-bold mb-4">🗜️ Compression Statistics</h3>
        <div class="space-y-4">
          <div class="flex justify-between items-center p-3 bg-slate-700/30 rounded-lg">
            <span class="text-slate-300">Successful</span>
            <span class="font-bold text-green-400">{{ store.results.filter((r) => r.success).length }}</span>
          </div>
          <div class="flex justify-between items-center p-3 bg-slate-700/30 rounded-lg">
            <span class="text-slate-300">Failed</span>
            <span class="font-bold text-red-400">{{ store.results.filter((r) => !r.success).length }}</span>
          </div>
          <div class="flex justify-between items-center p-3 bg-slate-700/30 rounded-lg">
            <span class="text-slate-300">Total Time</span>
            <span class="font-bold">
              {{ totalProcessingTime > 0 ? (totalProcessingTime / 1000).toFixed(1) + 's' : '-' }}
            </span>
          </div>
        </div>
      </div>
    </div>

    <!-- Results Table -->
    <div v-if="store.results.length > 0" class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
      <h3 class="text-xl font-bold mb-4">📋 Detailed Results</h3>
      <div class="overflow-x-auto">
        <table class="w-full text-sm">
          <thead>
            <tr class="border-b border-slate-700">
              <th class="text-left py-3 px-4 font-semibold text-slate-300">File</th>
              <th class="text-right py-3 px-4 font-semibold text-slate-300">Original</th>
              <th class="text-right py-3 px-4 font-semibold text-slate-300">Compressed</th>
              <th class="text-right py-3 px-4 font-semibold text-slate-300">Ratio</th>
              <th class="text-right py-3 px-4 font-semibold text-slate-300">Time</th>
              <th class="text-center py-3 px-4 font-semibold text-slate-300">Status</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="(result, idx) in store.results"
              :key="idx"
              class="border-b border-slate-700/50 hover:bg-slate-700/30 transition"
            >
              <td class="py-3 px-4 truncate">{{ result.filename }}</td>
              <td class="text-right py-3 px-4">{{ formatSize(result.original_size) }}</td>
              <td class="text-right py-3 px-4">{{ formatSize(result.compressed_size) }}</td>
              <td class="text-right py-3 px-4 font-mono">{{ result.compression_ratio }}%</td>
              <td class="text-right py-3 px-4">{{ (result.processing_time_ms / 1000).toFixed(2) }}s</td>
              <td class="text-center py-3 px-4">
                {{ result.success ? '✅' : '❌' }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <!-- Export Options -->
    <div v-if="store.results.length > 0" class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
      <h3 class="text-xl font-bold mb-4">📤 Export</h3>
      <div class="flex gap-4">
        <button class="flex-1 px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded-lg font-medium transition" @click="exportCSV">
          📊 Export as CSV
        </button>
        <button class="flex-1 px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded-lg font-medium transition" @click="exportJSON">
          📄 Export as JSON
        </button>
      </div>
    </div>

    <!-- Empty State -->
    <div v-else class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-8 text-center">
      <p class="text-4xl mb-4">📭</p>
      <p class="text-slate-400">No compression results yet. Start compressing files to see statistics here.</p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useCompressionStore } from '../stores/compression'

const store = useCompressionStore()

const totalProcessingTime = computed(() => {
  return store.results.reduce((sum, r) => sum + r.processing_time_ms, 0)
})

function formatSize(bytes: number): string {
  if (bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return (Math.round((bytes / Math.pow(k, i)) * 100) / 100).toFixed(2) + ' ' + sizes[i]
}

function exportCSV(): void {
  let csv = 'Filename,Original Size,Compressed Size,Compression Ratio,Processing Time (ms),Status\n'
  store.results.forEach((result) => {
    csv += `"${result.filename}",${result.original_size},${result.compressed_size},${result.compression_ratio},${result.processing_time_ms},"${result.success ? 'Success' : 'Failed'}"\n`
  })

  const blob = new Blob([csv], { type: 'text/csv' })
  downloadFile(blob, 'compression_results.csv')
}

function exportJSON(): void {
  const data = {
    exportDate: new Date().toISOString(),
    totalFiles: store.results.length,
    totalSaved: store.totalSaved,
    successRate: store.successRate,
    results: store.results,
  }

  const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' })
  downloadFile(blob, 'compression_results.json')
}

function downloadFile(blob: Blob, filename: string): void {
  const url = URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = url
  link.download = filename
  document.body.appendChild(link)
  link.click()
  document.body.removeChild(link)
  URL.revokeObjectURL(url)
}
</script>
