import { useState } from 'react';
import { invoke } from '@tauri-apps/api/tauri';
import {
  Folder,
  Play,
  Settings,
  FileImage,
  Video,
  CheckCircle,
  AlertCircle,
  Loader,
} from 'lucide-react';
import FileListView from './FileListView';
import SettingsPanel from './SettingsPanel';
import ResultsView from './ResultsView';

interface CompressorInterfaceProps {
  selectedFolder: string | null;
  onSelectFolder: () => void;
  isLoading: boolean;
  setIsLoading: (loading: boolean) => void;
}

interface MediaFile {
  path: string;
  filename: string;
  file_type: string;
  size_bytes: number;
}

interface CompressionResult {
  file_path: string;
  filename: string;
  original_size: number;
  compressed_size: number;
  compression_ratio: number;
  success: boolean;
  error_message?: string;
  processing_time_ms: number;
}

export default function CompressorInterface({
  selectedFolder,
  onSelectFolder,
  isLoading,
  setIsLoading,
}: CompressorInterfaceProps) {
  const [files, setFiles] = useState<MediaFile[]>([]);
  const [results, setResults] = useState<CompressionResult[]>([]);
  const [activeTab, setActiveTab] = useState<'files' | 'settings' | 'results'>('files');
  const [quality, setQuality] = useState(80);
  const [targetFormat, setTargetFormat] = useState('webp');
  const [overwriteOriginal, setOverwriteOriginal] = useState(true);
  const [isScanning, setIsScanning] = useState(false);

  const handleScanFolder = async () => {
    if (!selectedFolder) return;

    setIsScanning(true);
    try {
      const scannedFiles: MediaFile[] = await invoke('scan_files', {
        folder: selectedFolder,
      });
      setFiles(scannedFiles);
      setActiveTab('files');
    } catch (error) {
      console.error('Error scanning folder:', error);
    } finally {
      setIsScanning(false);
    }
  };

  const handleCompress = async () => {
    if (files.length === 0) return;

    setIsLoading(true);
    setActiveTab('results');
    try {
      const compressionResults: CompressionResult[] = await invoke(
        'compress_files',
        {
          files,
          settings: {
            quality,
            target_format: targetFormat,
            overwrite_original: overwriteOriginal,
            create_backup: true,
            output_folder: null,
            adaptive_compression: true,
            max_width: 4096,
            max_height: 4096,
          },
        }
      );
      setResults(compressionResults);
    } catch (error) {
      console.error('Error compressing files:', error);
    } finally {
      setIsLoading(false);
    }
  };

  const totalOriginalSize = files.reduce((sum, f) => sum + f.size_bytes, 0);
  const successCount = results.filter((r) => r.success).length;
  const totalCompressed = results.reduce((sum, r) => sum + r.compressed_size, 0);
  const totalSaved = totalOriginalSize - totalCompressed;

  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-900 via-slate-800 to-slate-900 text-white">
      <div className="max-w-7xl mx-auto px-4 py-8">
        <header className="mb-8">
          <div className="flex items-center gap-3 mb-4">
            <FileImage className="w-8 h-8 text-blue-400" />
            <h1 className="text-4xl font-bold">Media Compressor</h1>
          </div>
          <p className="text-slate-400 text-lg">
            Compress images and videos to minimal size with adaptive quality
          </p>
        </header>

        <div className="grid grid-cols-1 lg:grid-cols-4 gap-6 mb-8">
          <div className="lg:col-span-3 space-y-6">
            <div className="bg-slate-800/50 backdrop-blur border border-slate-700/50 rounded-lg p-6">
              <div className="flex items-center justify-between mb-6">
                <h2 className="text-2xl font-bold">Select Folder</h2>
                <Folder className="w-6 h-6 text-blue-400" />
              </div>

              <div className="space-y-4">
                <button
                  onClick={onSelectFolder}
                  className="w-full bg-blue-600 hover:bg-blue-700 text-white font-semibold py-3 px-4 rounded-lg transition flex items-center justify-center gap-2"
                >
                  <Folder className="w-5 h-5" />
                  Browse Folder
                </button>

                {selectedFolder && (
                  <div className="bg-slate-700/50 p-4 rounded-lg">
                    <p className="text-sm text-slate-300">Selected Folder:</p>
                    <p className="text-slate-100 truncate font-mono text-sm mt-1">
                      {selectedFolder}
                    </p>
                  </div>
                )}

                <button
                  onClick={handleScanFolder}
                  disabled={!selectedFolder || isScanning}
                  className="w-full bg-emerald-600 hover:bg-emerald-700 disabled:bg-slate-600 disabled:cursor-not-allowed text-white font-semibold py-3 px-4 rounded-lg transition flex items-center justify-center gap-2"
                >
                  {isScanning ? (
                    <>
                      <Loader className="w-5 h-5 animate-spin" />
                      Scanning...
                    </>
                  ) : (
                    <>
                      <FileImage className="w-5 h-5" />
                      Scan Folder
                    </>
                  )}
                </button>
              </div>
            </div>

            <div className="bg-slate-800/50 backdrop-blur border border-slate-700/50 rounded-lg p-6">
              <div className="flex gap-2 mb-6">
                <button
                  onClick={() => setActiveTab('files')}
                  className={`flex items-center gap-2 px-4 py-2 rounded-lg font-semibold transition ${
                    activeTab === 'files'
                      ? 'bg-blue-600 text-white'
                      : 'bg-slate-700/50 text-slate-300 hover:bg-slate-600/50'
                  }`}
                >
                  <FileImage className="w-4 h-4" />
                  Files ({files.length})
                </button>
                <button
                  onClick={() => setActiveTab('settings')}
                  className={`flex items-center gap-2 px-4 py-2 rounded-lg font-semibold transition ${
                    activeTab === 'settings'
                      ? 'bg-blue-600 text-white'
                      : 'bg-slate-700/50 text-slate-300 hover:bg-slate-600/50'
                  }`}
                >
                  <Settings className="w-4 h-4" />
                  Settings
                </button>
                <button
                  onClick={() => setActiveTab('results')}
                  className={`flex items-center gap-2 px-4 py-2 rounded-lg font-semibold transition ${
                    activeTab === 'results'
                      ? 'bg-blue-600 text-white'
                      : 'bg-slate-700/50 text-slate-300 hover:bg-slate-600/50'
                  }`}
                >
                  <CheckCircle className="w-4 h-4" />
                  Results ({results.length})
                </button>
              </div>

              {activeTab === 'files' && (
                <FileListView files={files} />
              )}

              {activeTab === 'settings' && (
                <SettingsPanel
                  quality={quality}
                  setQuality={setQuality}
                  targetFormat={targetFormat}
                  setTargetFormat={setTargetFormat}
                  overwriteOriginal={overwriteOriginal}
                  setOverwriteOriginal={setOverwriteOriginal}
                />
              )}

              {activeTab === 'results' && (
                <ResultsView results={results} />
              )}
            </div>

            {files.length > 0 && (
              <button
                onClick={handleCompress}
                disabled={isLoading}
                className="w-full bg-gradient-to-r from-purple-600 to-pink-600 hover:from-purple-700 hover:to-pink-700 disabled:from-slate-600 disabled:to-slate-600 disabled:cursor-not-allowed text-white font-bold py-4 px-6 rounded-lg transition text-lg flex items-center justify-center gap-3"
              >
                {isLoading ? (
                  <>
                    <Loader className="w-6 h-6 animate-spin" />
                    Compressing...
                  </>
                ) : (
                  <>
                    <Play className="w-6 h-6" />
                    Start Compression
                  </>
                )}
              </button>
            )}
          </div>

          <div className="bg-slate-800/50 backdrop-blur border border-slate-700/50 rounded-lg p-6 h-fit">
            <h3 className="font-bold text-lg mb-4">Statistics</h3>
            <div className="space-y-4">
              <div>
                <p className="text-sm text-slate-400">Files Found</p>
                <p className="text-2xl font-bold text-blue-400">{files.length}</p>
              </div>
              <div>
                <p className="text-sm text-slate-400">Processed</p>
                <p className="text-2xl font-bold text-emerald-400">{successCount}</p>
              </div>
              <div>
                <p className="text-sm text-slate-400">Original Size</p>
                <p className="text-lg font-bold">
                  {(totalOriginalSize / (1024 * 1024)).toFixed(2)} MB
                </p>
              </div>
              <div>
                <p className="text-sm text-slate-400">Space Saved</p>
                <p className="text-lg font-bold text-green-400">
                  {(totalSaved / (1024 * 1024)).toFixed(2)} MB
                </p>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
