import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { MediaFile, CompressionResult, CompressionSettings } from '../types'

export const useCompressionStore = defineStore('compression', () => {
  // State
  const files = ref<MediaFile[]>([])
  const selectedFolder = ref<string | null>(null)
  const isCompressing = ref(false)
  const progress = ref(0)
  const currentFile = ref<string | null>(null)
  const results = ref<CompressionResult[]>([])
  const filesProcessed = ref(0)
  const totalSize = ref(0)
  const savedSize = ref(0)
  const totalSaved = ref(0)

  const settings = ref<CompressionSettings>({
    quality: 80,
    target_format: 'webp',
    overwrite_original: false,
    create_backup: false,
    adaptive_compression: true,
    strip_metadata: true,
    use_parallel: true,
    keep_in_subfolder: false,
  })

  // Computed
  const compressionRatio = computed(() => {
    if (totalSize.value === 0) return 0
    return ((totalSize.value - savedSize.value) / totalSize.value) * 100
  })

  const successRate = computed(() => {
    if (results.value.length === 0) return 0
    const successful = results.value.filter((r) => r.success).length
    return (successful / results.value.length) * 100
  })

  const averageCompressionRatio = computed(() => {
    if (results.value.length === 0) return 0
    const sum = results.value.reduce((acc, r) => acc + r.compression_ratio, 0)
    return sum / results.value.length
  })

  // Actions
  async function selectFolder() {
    try {
      const folder = await invoke<string | null>('select_folder')
      if (folder) {
        selectedFolder.value = folder
        await scanFiles()
      }
    } catch (error) {
      console.error('Error selecting folder:', error)
      throw new Error(`Failed to select folder: ${error}`)
    }
  }

  async function scanFiles() {
    if (!selectedFolder.value) return

    try {
      const scanned = await invoke<MediaFile[]>('scan_files', {
        folder: selectedFolder.value,
      })
      files.value = scanned
      totalSize.value = scanned.reduce((sum, f) => sum + f.size_bytes, 0)
    } catch (error) {
      console.error('Error scanning files:', error)
      files.value = []
      totalSize.value = 0
      throw new Error(`Failed to scan files: ${error}`)
    }
  }

  async function startCompression() {
    if (files.value.length === 0) return

    isCompressing.value = true
    progress.value = 0
    results.value = []
    filesProcessed.value = 0
    savedSize.value = 0

    try {
      const compressionResults = await invoke<CompressionResult[]>('compress_files', {
        files: files.value,
        settings: settings.value,
      })

      results.value = compressionResults
      filesProcessed.value = compressionResults.length
      savedSize.value = compressionResults.reduce(
        (sum, r) => sum + Math.max(0, r.original_size - r.compressed_size),
        0
      )
      totalSaved.value = savedSize.value
      progress.value = 100
    } catch (error) {
      console.error('Error during compression:', error)
      throw new Error(`Compression failed: ${error}`)
    } finally {
      isCompressing.value = false
    }
  }

  function cancelCompression() {
    if (isCompressing.value) {
      invoke('cancel_compression').catch(console.error)
      isCompressing.value = false
    }
  }

  function updateSettings(newSettings: Partial<CompressionSettings>) {
    settings.value = { ...settings.value, ...newSettings }
  }

  function clearResults() {
    results.value = []
    filesProcessed.value = 0
    savedSize.value = 0
    progress.value = 0
  }

  function resetAll() {
    files.value = []
    selectedFolder.value = null
    results.value = []
    filesProcessed.value = 0
    totalSize.value = 0
    savedSize.value = 0
    progress.value = 0
    isCompressing.value = false
  }

  return {
    // State
    files,
    selectedFolder,
    isCompressing,
    progress,
    currentFile,
    results,
    filesProcessed,
    totalSize,
    savedSize,
    totalSaved,
    settings,

    // Computed
    compressionRatio,
    successRate,
    averageCompressionRatio,

    // Actions
    selectFolder,
    scanFiles,
    startCompression,
    cancelCompression,
    updateSettings,
    clearResults,
    resetAll,
  }
})
