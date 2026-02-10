export interface MediaFile {
  path: string
  filename: string
  file_type: FileType
  size_bytes: number
  dimensions?: [number, number]
  duration_seconds?: number
}

export interface FileType {
  image?: ImageFormat
  video?: VideoFormat
}

export type ImageFormat = 'JPEG' | 'PNG' | 'WebP' | 'AVIF' | 'GIF'
export type VideoFormat = 'MP4' | 'WebM' | 'AVI' | 'MOV' | 'MKV' | 'FLV'

export type TargetFormat = 'webp' | 'avif' | 'jpeg' | 'png' | 'original'

export interface CompressionSettings {
  quality: number
  target_format: TargetFormat
  overwrite_original: boolean
  create_backup: boolean
  output_folder?: string
  adaptive_compression: boolean
  max_width?: number
  max_height?: number
  strip_metadata: boolean
  use_parallel: boolean
  keep_in_subfolder: boolean
}

export type VideoTargetFormat = 'mp4' | 'webm' | 'mkv'

export interface VideoCompressionSettings {
  quality: number
  target_format: VideoTargetFormat
  output_folder?: string
  bitrate?: string
  width?: number
  height?: number
  fps?: number
}

export interface CompressionResult {
  file_path: string
  filename: string
  original_size: number
  compressed_size: number
  compression_ratio: number
  success: boolean
  error_message?: string
  processing_time_ms: number
  output_format?: string
}

export interface VideoInfo {
  duration_seconds: number
  width: number
  height: number
  fps: number
  bitrate_kbps: number
}

export interface FileInfo {
  path: string
  filename: string
  size_bytes: number
  file_type: string
}

export interface CompressionPreset {
  name: string
  quality: number
  target_format: string
  adaptive: boolean
  max_width?: number
  max_height?: number
}

export interface CompressionStats {
  total_files: number
  successful_compressions: number
  failed_compressions: number
  total_original_size: number
  total_compressed_size: number
  total_time_ms: number
}

export interface CompressionResultExt extends CompressionResult {
  size_saved(): number
}
