<template>
  <div class="space-y-6">
    <!-- Compression Presets -->
    <div class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
      <h3 class="text-xl font-bold mb-4">Compression Presets</h3>
      <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
        <button
          v-for="preset in presets"
          :key="preset.name"
          class="p-4 rounded-lg bg-slate-700/50 hover:bg-slate-700 border border-slate-600/50 hover:border-blue-500 transition text-left"
          @click="applyPreset(preset)"
        >
          <p class="font-semibold">{{ preset.name }}</p>
          <p class="text-xs text-slate-400 mt-1">
            Quality: {{ preset.quality }}% • {{ preset.format.toUpperCase() }}
          </p>
          <p class="text-xs text-slate-500 mt-2">{{ preset.description }}</p>
        </button>
      </div>
    </div>

    <!-- Global Settings -->
    <div class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
      <h3 class="text-xl font-bold mb-4">Global Settings</h3>
      <div class="space-y-4">
        <div class="border-t border-slate-700 pt-4">
          <label class="flex items-center gap-3 cursor-pointer">
            <input
              type="checkbox"
              :checked="store.settings.adaptive_compression"
              class="w-4 h-4 rounded accent-blue-500"
              @change="updateSetting('adaptive_compression', !store.settings.adaptive_compression)"
            />
            <div>
              <p class="font-medium">Adaptive Compression</p>
              <p class="text-xs text-slate-400">Automatically adjust quality based on image content</p>
            </div>
          </label>
        </div>

        <div class="border-t border-slate-700 pt-4">
          <label class="flex items-center gap-3 cursor-pointer">
            <input
              type="checkbox"
              :checked="store.settings.strip_metadata"
              class="w-4 h-4 rounded accent-blue-500"
              @change="updateSetting('strip_metadata', !store.settings.strip_metadata)"
            />
            <div>
              <p class="font-medium">Strip Metadata</p>
              <p class="text-xs text-slate-400">Remove EXIF and other metadata</p>
            </div>
          </label>
        </div>

        <div class="border-t border-slate-700 pt-4">
          <label class="flex items-center gap-3 cursor-pointer">
            <input
              type="checkbox"
              :checked="store.settings.use_parallel"
              class="w-4 h-4 rounded accent-blue-500"
              @change="updateSetting('use_parallel', !store.settings.use_parallel)"
            />
            <div>
              <p class="font-medium">Parallel Processing</p>
              <p class="text-xs text-slate-400">Use all CPU cores for faster compression</p>
            </div>
          </label>
        </div>

        <div class="border-t border-slate-700 pt-4">
          <label class="flex items-center gap-3 cursor-pointer">
            <input
              type="checkbox"
              :checked="store.settings.create_backup"
              class="w-4 h-4 rounded accent-blue-500"
              @change="updateSetting('create_backup', !store.settings.create_backup)"
            />
            <div>
              <p class="font-medium">Create Backup</p>
              <p class="text-xs text-slate-400">Keep original files in .backup folder</p>
            </div>
          </label>
        </div>

        <div class="border-t border-slate-700 pt-4">
          <label class="flex items-center gap-3 cursor-pointer">
            <input
              type="checkbox"
              :checked="store.settings.overwrite_original"
              class="w-4 h-4 rounded accent-blue-500"
              @change="updateSetting('overwrite_original', !store.settings.overwrite_original)"
            />
            <div>
              <p class="font-medium">Overwrite Original</p>
              <p class="text-xs text-slate-400">Replace original files with compressed versions</p>
            </div>
          </label>
        </div>
      </div>
    </div>

    <!-- Size Constraints -->
    <div class="bg-slate-800/50 backdrop-blur border border-slate-700 rounded-xl p-6">
      <h3 class="text-xl font-bold mb-4">Size Constraints</h3>
      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div>
          <label class="block text-sm font-medium mb-2">Max Width (pixels)</label>
          <input
            type="number"
            :value="store.settings.max_width || 4096"
            class="w-full px-4 py-2 bg-slate-700 border border-slate-600 rounded-lg text-white"
            @input="updateSetting('max_width', parseInt(($event.target as HTMLInputElement).value))"
          />
        </div>
        <div>
          <label class="block text-sm font-medium mb-2">Max Height (pixels)</label>
          <input
            type="number"
            :value="store.settings.max_height || 2160"
            class="w-full px-4 py-2 bg-slate-700 border border-slate-600 rounded-lg text-white"
            @input="updateSetting('max_height', parseInt(($event.target as HTMLInputElement).value))"
          />
        </div>
      </div>
    </div>

    <!-- Information -->
    <div class="bg-blue-900/30 border border-blue-800 rounded-xl p-4">
      <p class="text-sm text-blue-300">
        💡 <strong>Preset Guide:</strong> Web Optimized for quick loading, Balanced for quality/size trade-off,
        Archival for maximum quality, Minimal for extreme compression.
      </p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useCompressionStore } from '../stores/compression'

const store = useCompressionStore()

const presets = [
  {
    name: '📱 Web Optimized',
    quality: 60,
    format: 'webp',
    description: 'Best for web - small files, fast loading',
  },
  {
    name: '⚖️ Balanced',
    quality: 80,
    format: 'webp',
    description: 'Good quality with reasonable file sizes',
  },
  {
    name: '🎨 Archival',
    quality: 95,
    format: 'png',
    description: 'Maximum quality for preservation',
  },
  {
    name: '🗜️ Minimal Size',
    quality: 40,
    format: 'webp',
    description: 'Extreme compression, noticeable quality loss',
  },
]

function applyPreset(preset: any): void {
  store.updateSettings({
    quality: preset.quality,
    target_format: preset.format,
  })
}

function updateSetting(key: string, value: any): void {
  const settings = { [key]: value }
  store.updateSettings(settings as any)
}
</script>
